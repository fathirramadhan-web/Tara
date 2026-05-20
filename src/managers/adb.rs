use crate::error::{TaraError, TaraResult};
use crate::models::{DeviceInfo, LiveEvent};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, broadcast};

#[derive(Clone)]
pub struct AdbManager {
    custom_adb_path: Arc<Mutex<Option<String>>>,
    logcat_tasks: Arc<Mutex<HashMap<String, Child>>>,
}

impl Default for AdbManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AdbManager {
    pub fn new() -> Self {
        Self {
            custom_adb_path: Arc::new(Mutex::new(None)),
            logcat_tasks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn set_custom_adb_path(&self, path: Option<String>) {
        let mut guard = self.custom_adb_path.lock().await;
        *guard = path.filter(|s| !s.trim().is_empty());
    }

    pub async fn resolve_adb_binary(&self) -> Option<String> {
        if let Some(custom) = self.custom_adb_path.lock().await.clone()
            && Path::new(&custom).exists()
        {
            return Some(custom);
        }
        resolve_adb_path_sync()
    }

    async fn run_adb(&self, args: &[&str]) -> TaraResult<Vec<u8>> {
        let bin = self.resolve_adb_binary().await.ok_or_else(|| {
            TaraError::Process(
                "ADB executable not found. Configure ANDROID_HOME or adb path in Settings."
                    .into(),
            )
        })?;

        let output = Command::new(bin)
            .args(args)
            .output()
            .await
            .map_err(|e| TaraError::Process(format!("Failed running adb: {e}")))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(TaraError::Process(format!("adb error: {}", stderr.trim())));
        }
        Ok(output.stdout)
    }

    pub async fn list_devices(&self, include_virtual: bool) -> Vec<DeviceInfo> {
        let mut devices = Vec::new();
        if let Ok(raw) = self.run_adb(&["devices", "-l"]).await {
            let stdout = String::from_utf8_lossy(&raw);
            let parsed = parse_adb_devices_output(&stdout);
            for mut dev in parsed {
                if dev.state == "device" {
                    if let Ok(ver) = self
                        .run_adb(&["-s", &dev.udid, "shell", "getprop", "ro.build.version.release"])
                        .await
                    {
                        let v = String::from_utf8_lossy(&ver).trim().to_string();
                        if !v.is_empty() {
                            dev.android_version = v;
                        }
                    }
                    if let Ok(sdk) = self
                        .run_adb(&["-s", &dev.udid, "shell", "getprop", "ro.build.version.sdk"])
                        .await
                    {
                        let s = String::from_utf8_lossy(&sdk).trim().to_string();
                        if !s.is_empty() {
                            dev.api_level = s;
                        }
                    }
                    if let Ok(mfg) = self
                        .run_adb(&["-s", &dev.udid, "shell", "getprop", "ro.product.manufacturer"])
                        .await
                    {
                        let m = String::from_utf8_lossy(&mfg).trim().to_string();
                        if !m.is_empty() {
                            dev.manufacturer = m;
                        }
                    }
                    if let Ok(wm) = self
                        .run_adb(&["-s", &dev.udid, "shell", "wm", "size"])
                        .await
                    {
                        let s = String::from_utf8_lossy(&wm);
                        if let Some(res) = s.split(':').nth(1) {
                            dev.resolution = res.trim().to_string();
                        }
                    }
                    if let Ok(bat) = self
                        .run_adb(&["-s", &dev.udid, "shell", "dumpsys", "battery"])
                        .await
                    {
                        let b = String::from_utf8_lossy(&bat);
                        for line in b.lines() {
                            if let Some(val) = line.trim().strip_prefix("level:")
                                && let Ok(pct) = val.trim().parse::<u8>()
                            {
                                dev.battery_level = Some(pct);
                                break;
                            }
                        }
                    }
                }
                devices.push(dev);
            }
        }

        if include_virtual {
            devices.extend(virtual_devices());
        }
        devices
    }

    pub async fn install_apk(&self, udid: &str, apk_path: &Path) -> TaraResult<String> {
        if udid.starts_with("virtual-") {
            return Ok(format!(
                "Installed {} into virtual device {udid}",
                apk_path.file_name().unwrap_or_default().to_string_lossy()
            ));
        }
        let path_str = apk_path
            .to_str()
            .ok_or_else(|| TaraError::Validation("Invalid APK path".into()))?;
        let out = self
            .run_adb(&["-s", udid, "install", "-r", path_str])
            .await?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    pub async fn uninstall_package(&self, udid: &str, package_name: &str) -> TaraResult<String> {
        if udid.starts_with("virtual-") {
            return Ok(format!("Uninstalled {package_name} from virtual device {udid}"));
        }
        let out = self
            .run_adb(&["-s", udid, "uninstall", package_name])
            .await?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    pub async fn capture_screenshot_png(&self, udid: &str) -> TaraResult<Vec<u8>> {
        self.run_adb(&["-s", udid, "exec-out", "screencap", "-p"])
            .await
    }

    pub async fn dump_ui_xml(&self, udid: &str) -> TaraResult<String> {
        let _ = self
            .run_adb(&["-s", udid, "shell", "uiautomator", "dump", "/sdcard/tara_dump.xml"])
            .await?;
        let raw = self
            .run_adb(&["-s", udid, "shell", "cat", "/sdcard/tara_dump.xml"])
            .await?;
        Ok(String::from_utf8_lossy(&raw).to_string())
    }

    pub async fn read_logcat_tail(&self, udid: &str, lines: usize) -> TaraResult<Vec<String>> {
        if udid.starts_with("virtual-") {
            return Ok(vec![
                "05-13 10:00:01.102  1000  1040 I ShopTara: MainActivity resumed in NATIVE_APP".into(),
                "05-13 10:00:01.410  1000  1040 D UiAutomator2: Accessibility bridge active".into(),
                "05-13 10:00:02.005  1000  1122 I Chromium: WebView context WEBVIEW_com.tara.shopdemo ready".into(),
            ]);
        }
        let n = lines.clamp(10, 500).to_string();
        let raw = self
            .run_adb(&["-s", udid, "logcat", "-d", "-t", &n, "-v", "time"])
            .await?;
        Ok(String::from_utf8_lossy(&raw)
            .lines()
            .map(|s| s.to_string())
            .collect())
    }

    pub async fn start_logcat_stream(
        &self,
        udid: String,
        tag_filter: Option<String>,
        tx: broadcast::Sender<LiveEvent>,
    ) -> TaraResult<()> {
        self.stop_logcat_stream(&udid).await;
        if udid.starts_with("virtual-") {
            let _ = tx.send(LiveEvent::LogcatLine {
                udid: udid.clone(),
                line: "Virtual device logcat stream started".into(),
            });
            return Ok(());
        }
        let bin = self
            .resolve_adb_binary()
            .await
            .ok_or_else(|| TaraError::Process("ADB binary not found".into()))?;
        let mut cmd = Command::new(bin);
        cmd.arg("-s").arg(&udid).arg("logcat").arg("-v").arg("time");
        if let Some(tag) = tag_filter.filter(|t| !t.trim().is_empty()) {
            cmd.arg(format!("{tag}:V")).arg("*:S");
        }
        cmd.stdout(Stdio::piped()).stderr(Stdio::null());

        let mut child = cmd
            .spawn()
            .map_err(|e| TaraError::Process(format!("Failed starting logcat: {e}")))?;
        if let Some(stdout) = child.stdout.take() {
            let udid_clone = udid.clone();
            tokio::spawn(async move {
                let mut reader = BufReader::new(stdout).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    let _ = tx.send(LiveEvent::LogcatLine {
                        udid: udid_clone.clone(),
                        line,
                    });
                }
            });
        }

        self.logcat_tasks.lock().await.insert(udid, child);
        Ok(())
    }

    pub async fn stop_logcat_stream(&self, udid: &str) {
        if let Some(mut child) = self.logcat_tasks.lock().await.remove(udid) {
            let _ = child.kill().await;
        }
    }

    pub async fn connect_device(&self, target: &str) -> TaraResult<String> {
        let trimmed = target.trim();
        if trimmed.is_empty() {
            return Err(TaraError::Validation("ADB target address is required".into()));
        }
        let out = self.run_adb(&["connect", trimmed]).await?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    pub async fn disconnect_device(&self, target: &str) -> TaraResult<String> {
        let out = self.run_adb(&["disconnect", target.trim()]).await?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    pub async fn auto_connect_mumu(&self) -> TaraResult<Vec<String>> {
        let mut results = Vec::new();
        let candidates = [
            "D:\\Program Files\\Netease\\MuMuPlayer\\nx_main\\MuMuManager.exe",
            "C:\\Program Files\\Netease\\MuMuPlayer\\nx_main\\MuMuManager.exe",
            "D:\\Program Files\\Netease\\MuMuPlayerGlobal-12.0\\shell\\MuMuManager.exe",
            "C:\\Program Files\\Netease\\MuMuPlayerGlobal-12.0\\shell\\MuMuManager.exe",
        ];

        let mut ports = Vec::new();
        for mgr in candidates {
            if Path::new(mgr).exists()
                && let Ok(out) = Command::new(mgr).args(["info", "-v", "all"]).output().await
                && out.status.success()
                && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&out.stdout)
                && let Some(obj) = val.as_object()
            {
                for info in obj.values() {
                    if info["is_android_started"].as_bool() == Some(true)
                        && let Some(port) = info["adb_port"].as_u64()
                    {
                        let ip = info["adb_host_ip"].as_str().unwrap_or("127.0.0.1");
                        ports.push(format!("{ip}:{port}"));
                    }
                }
            }
        }

        if ports.is_empty() {
            ports.push("127.0.0.1:16384".into());
        }

        for target in ports {
            if let Ok(msg) = self.connect_device(&target).await {
                results.push(msg);
            }
        }
        Ok(results)
    }
}

pub fn virtual_devices() -> Vec<DeviceInfo> {
    vec![
        DeviceInfo {
            udid: "virtual-pixel-8".into(),
            state: "device".into(),
            model: "Pixel 8 (Virtual)".into(),
            manufacturer: "Google".into(),
            android_version: "14".into(),
            api_level: "34".into(),
            resolution: "1080x1920".into(),
            battery_level: Some(100),
            is_emulator: true,
            is_virtual: true,
        },
        DeviceInfo {
            udid: "virtual-galaxy-s24".into(),
            state: "device".into(),
            model: "Galaxy S24 (Virtual)".into(),
            manufacturer: "Samsung".into(),
            android_version: "14".into(),
            api_level: "34".into(),
            resolution: "1080x1920".into(),
            battery_level: Some(98),
            is_emulator: true,
            is_virtual: true,
        },
    ]
}

pub fn resolve_adb_path_sync() -> Option<String> {
    let exe_name = if cfg!(windows) { "adb.exe" } else { "adb" };
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(exe_name);
            if candidate.exists() {
                return Some(candidate.to_string_lossy().to_string());
            }
        }
    }

    for env_key in ["ANDROID_HOME", "ANDROID_SDK_ROOT"] {
        if let Ok(sdk) = std::env::var(env_key) {
            let candidate = PathBuf::from(sdk).join("platform-tools").join(exe_name);
            if candidate.exists() {
                return Some(candidate.to_string_lossy().to_string());
            }
        }
    }

    if cfg!(windows)
        && let Ok(local) = std::env::var("LOCALAPPDATA")
    {
        let candidate = PathBuf::from(local)
            .join("Android")
            .join("Sdk")
            .join("platform-tools")
            .join(exe_name);
        if candidate.exists() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }

    None
}

pub fn parse_adb_devices_output(output: &str) -> Vec<DeviceInfo> {
    let mut list = Vec::new();
    for line in output.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('*') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() < 2 {
            continue;
        }
        let udid = parts[0].to_string();
        let state = parts[1].to_string();
        let mut model = udid.clone();
        for token in &parts[2..] {
            if let Some(m) = token.strip_prefix("model:") {
                model = m.replace('_', " ");
            }
        }
        let is_emulator = udid.starts_with("emulator-");
        list.push(DeviceInfo {
            udid,
            state,
            model,
            manufacturer: "Android".into(),
            android_version: "Unknown".into(),
            api_level: "Unknown".into(),
            resolution: "1080x1920".into(),
            battery_level: None,
            is_emulator,
            is_virtual: false,
        });
    }
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_adb_devices_l_output() {
        let raw = "List of devices attached\nemulator-5554          device product:sdk_gphone64_x86_64 model:sdk_gphone64_x86_64 device:emu64xa transport_id:1\nR58M12345AB            unauthorized usb:1-2 transport_id:2\n";
        let devs = parse_adb_devices_output(raw);
        assert_eq!(devs.len(), 2);
        assert_eq!(devs[0].udid, "emulator-5554");
        assert_eq!(devs[0].state, "device");
        assert!(devs[0].is_emulator);
        assert_eq!(devs[1].state, "unauthorized");
        assert!(!devs[1].is_emulator);
    }
}
