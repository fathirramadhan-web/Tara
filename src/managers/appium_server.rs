use crate::error::{TaraError, TaraResult};
use crate::models::{AppiumServerConfig, AppiumServerStatus, LiveEvent};
use chrono::Utc;
use std::collections::{HashMap, VecDeque};
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};
use tokio::sync::{Mutex, broadcast};

struct ManagedServer {
    config: AppiumServerConfig,
    child: Option<Child>,
    pid: Option<u32>,
    started_at: Option<String>,
    logs: Arc<Mutex<VecDeque<String>>>,
}

#[derive(Clone)]
pub struct AppiumServerManager {
    servers: Arc<Mutex<HashMap<String, ManagedServer>>>,
}

impl Default for AppiumServerManager {
    fn default() -> Self {
        Self::new()
    }
}

impl AppiumServerManager {
    pub fn new() -> Self {
        let mut map = HashMap::new();
        let default_cfg = AppiumServerConfig {
            id: "default-appium".into(),
            name: "Local Appium 2 Primary".into(),
            host: "127.0.0.1".into(),
            port: 4723,
            base_path: "/".into(),
            relaxed_security: true,
            allow_cors: true,
        };
        map.insert(
            default_cfg.id.clone(),
            ManagedServer {
                config: default_cfg,
                child: None,
                pid: None,
                started_at: None,
                logs: Arc::new(Mutex::new(VecDeque::with_capacity(200))),
            },
        );
        Self {
            servers: Arc::new(Mutex::new(map)),
        }
    }

    fn build_url(cfg: &AppiumServerConfig) -> String {
        let base = if cfg.base_path.trim().is_empty() || cfg.base_path.trim() == "/" {
            String::new()
        } else {
            format!("/{}", cfg.base_path.trim().trim_matches('/'))
        };
        format!("http://{}:{}{}", cfg.host, cfg.port, base)
    }

    pub async fn list_servers(&self) -> Vec<AppiumServerStatus> {
        let mut guard = self.servers.lock().await;
        let mut result = Vec::new();
        for srv in guard.values_mut() {
            if let Some(child) = srv.child.as_mut()
                && let Ok(Some(_)) = child.try_wait()
            {
                srv.child = None;
                srv.pid = None;
                srv.started_at = None;
            }
            let logs_vec = srv.logs.lock().await.iter().cloned().collect();
            result.push(AppiumServerStatus {
                url: Self::build_url(&srv.config),
                config: srv.config.clone(),
                running: srv.child.is_some(),
                pid: srv.pid,
                started_at: srv.started_at.clone(),
                recent_logs: logs_vec,
            });
        }
        result.sort_by(|a, b| a.config.port.cmp(&b.config.port));
        result
    }

    pub async fn upsert_server(&self, cfg: AppiumServerConfig) -> AppiumServerStatus {
        let mut guard = self.servers.lock().await;
        let entry = guard.entry(cfg.id.clone()).or_insert_with(|| ManagedServer {
            config: cfg.clone(),
            child: None,
            pid: None,
            started_at: None,
            logs: Arc::new(Mutex::new(VecDeque::with_capacity(200))),
        });
        entry.config = cfg.clone();
        let logs_vec = entry.logs.lock().await.iter().cloned().collect();
        AppiumServerStatus {
            url: Self::build_url(&cfg),
            config: cfg,
            running: entry.child.is_some(),
            pid: entry.pid,
            started_at: entry.started_at.clone(),
            recent_logs: logs_vec,
        }
    }

    pub async fn delete_server(&self, id: &str) -> TaraResult<()> {
        let _ = self.stop_server(id).await;
        let mut guard = self.servers.lock().await;
        if guard.remove(id).is_none() {
            return Err(TaraError::NotFound(format!("Appium server {id}")));
        }
        Ok(())
    }

    pub async fn start_server(
        &self,
        id: &str,
        custom_appium_bin: Option<String>,
        android_home: Option<String>,
        adb_path: Option<String>,
        tx: broadcast::Sender<LiveEvent>,
    ) -> TaraResult<AppiumServerStatus> {
        let cfg = {
            let mut guard = self.servers.lock().await;
            let srv = guard
                .get_mut(id)
                .ok_or_else(|| TaraError::NotFound(format!("Appium server {id}")))?;
            if let Some(child) = srv.child.as_mut()
                && child.try_wait().ok().flatten().is_none()
            {
                let logs_vec = srv.logs.lock().await.iter().cloned().collect();
                return Ok(AppiumServerStatus {
                    url: Self::build_url(&srv.config),
                    config: srv.config.clone(),
                    running: true,
                    pid: srv.pid,
                    started_at: srv.started_at.clone(),
                    recent_logs: logs_vec,
                });
            }
            srv.config.clone()
        };

        let bin = custom_appium_bin
            .filter(|s| !s.trim().is_empty())
            .or_else(resolve_appium_binary)
            .ok_or_else(|| {
                TaraError::Process(
                    "Appium CLI not found. Install via 'npm install -g appium' and 'appium driver install uiautomator2'."
                        .into(),
                )
            })?;

        let mut args = vec![
            "server".to_string(),
            "--address".to_string(),
            cfg.host.clone(),
            "--port".to_string(),
            cfg.port.to_string(),
            "--base-path".to_string(),
            cfg.base_path.clone(),
        ];
        let help_text = read_appium_server_help(&bin).await;
        if cfg.relaxed_security {
            args.push("--relaxed-security".to_string());
        }
        if cfg.allow_cors && help_text.contains("--allow-cors") {
            args.push("--allow-cors".to_string());
        }
        if help_text.contains("--log-no-colors") {
            args.push("--log-no-colors".to_string());
        }

        let mut cmd = build_appium_command(&bin, &args);
        if let Some(sdk) = android_home.filter(|s| !s.trim().is_empty()) {
            cmd.env("ANDROID_HOME", &sdk);
            cmd.env("ANDROID_SDK_ROOT", &sdk);
        }
        if let Some(adb) = adb_path.filter(|s| !s.trim().is_empty())
            && let Some(parent) = std::path::Path::new(&adb).parent()
        {
            let cur = std::env::var_os("PATH").unwrap_or_default();
            let mut paths = vec![parent.to_path_buf()];
            paths.extend(std::env::split_paths(&cur));
            if let Ok(joined) = std::env::join_paths(paths) {
                cmd.env("PATH", joined);
            }
        }
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

        let mut child = cmd
            .spawn()
            .map_err(|e| TaraError::Process(format!("Failed spawning Appium ({bin}): {e}")))?;
        let pid = child.id();
        let started_at = Utc::now().to_rfc3339();

        let logs_arc = {
            let mut guard = self.servers.lock().await;
            let srv = guard
                .get_mut(id)
                .ok_or_else(|| TaraError::NotFound(format!("Appium server {id}")))?;
            srv.logs.lock().await.clear();
            srv.pid = pid;
            srv.started_at = Some(started_at.clone());
            srv.logs.clone()
        };

        if let Some(stdout) = child.stdout.take() {
            let logs = logs_arc.clone();
            let tx_out = tx.clone();
            let sid = id.to_string();
            tokio::spawn(async move {
                let mut reader = BufReader::new(stdout).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    push_log(&logs, &line).await;
                    let _ = tx_out.send(LiveEvent::AppiumLog {
                        server_id: sid.clone(),
                        line,
                        timestamp: Utc::now().to_rfc3339(),
                    });
                }
            });
        }

        if let Some(stderr) = child.stderr.take() {
            let logs = logs_arc.clone();
            let tx_err = tx.clone();
            let sid = id.to_string();
            tokio::spawn(async move {
                let mut reader = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    let formatted = format!("[stderr] {line}");
                    push_log(&logs, &formatted).await;
                    let _ = tx_err.send(LiveEvent::AppiumLog {
                        server_id: sid.clone(),
                        line: formatted,
                        timestamp: Utc::now().to_rfc3339(),
                    });
                }
            });
        }

        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        let still_running = child.try_wait().ok().flatten().is_none();

        let mut guard = self.servers.lock().await;
        let srv = guard
            .get_mut(id)
            .ok_or_else(|| TaraError::NotFound(format!("Appium server {id}")))?;
        if still_running {
            srv.child = Some(child);
        } else {
            srv.child = None;
            srv.pid = None;
            srv.started_at = None;
        }
        let logs_vec = srv.logs.lock().await.iter().cloned().collect();

        Ok(AppiumServerStatus {
            url: Self::build_url(&srv.config),
            config: srv.config.clone(),
            running: still_running,
            pid: if still_running { pid } else { None },
            started_at: if still_running { Some(started_at) } else { None },
            recent_logs: logs_vec,
        })
    }

    pub async fn stop_server(&self, id: &str) -> TaraResult<AppiumServerStatus> {
        let mut guard = self.servers.lock().await;
        let srv = guard
            .get_mut(id)
            .ok_or_else(|| TaraError::NotFound(format!("Appium server {id}")))?;

        if let Some(mut child) = srv.child.take() {
            if cfg!(windows)
                && let Some(pid) = srv.pid
            {
                let _ = Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .output()
                    .await;
            }
            let _ = child.kill().await;
        }
        srv.pid = None;
        srv.started_at = None;
        let logs_vec = srv.logs.lock().await.iter().cloned().collect();
        Ok(AppiumServerStatus {
            url: Self::build_url(&srv.config),
            config: srv.config.clone(),
            running: false,
            pid: None,
            started_at: None,
            recent_logs: logs_vec,
        })
    }

    pub async fn probe_url_status(url: &str) -> bool {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(2))
            .build();
        let Ok(client) = client else {
            return false;
        };
        let status_url = format!("{}/status", url.trim_end_matches('/'));
        client
            .get(status_url)
            .send()
            .await
            .is_ok_and(|r| r.status().is_success())
    }
}

fn build_appium_command(bin: &str, args: &[String]) -> Command {
    if cfg!(windows) && bin.ends_with(".cmd") {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(bin).args(args);
        c
    } else {
        let mut c = Command::new(bin);
        c.args(args);
        c
    }
}

async fn read_appium_server_help(bin: &str) -> String {
    let args = vec!["server".to_string(), "--help".to_string()];
    let mut cmd = build_appium_command(bin, &args);
    let Ok(out) = cmd.output().await else {
        return String::new();
    };
    String::from_utf8_lossy(&out.stdout).to_string()
}

async fn push_log(logs: &Arc<Mutex<VecDeque<String>>>, line: &str) {
    let mut guard = logs.lock().await;
    if guard.len() >= 250 {
        guard.pop_front();
    }
    guard.push_back(line.to_string());
}

pub fn resolve_appium_binary() -> Option<String> {
    let candidates = if cfg!(windows) {
        vec!["appium.cmd", "appium.exe", "appium"]
    } else {
        vec!["appium"]
    };
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            for name in &candidates {
                let full = dir.join(name);
                if full.exists() {
                    return Some(full.to_string_lossy().to_string());
                }
            }
        }
    }
    if cfg!(windows)
        && let Ok(appdata) = std::env::var("APPDATA")
    {
        let npm_bin = std::path::PathBuf::from(appdata).join("npm").join("appium.cmd");
        if npm_bin.exists() {
            return Some(npm_bin.to_string_lossy().to_string());
        }
    }
    None
}
