use crate::managers::adb::resolve_adb_path_sync;
use crate::managers::appium_server::resolve_appium_binary;
use crate::models::{DoctorCheck, DoctorReport};
use std::path::Path;
use tokio::process::Command;

async fn check_command(bin: &str, args: &[&str]) -> Option<String> {
    let mut cmd = if cfg!(windows) && bin.ends_with(".cmd") {
        let mut c = Command::new("cmd");
        c.arg("/C").arg(bin).args(args);
        c
    } else {
        let mut c = Command::new(bin);
        c.args(args);
        c
    };
    let out = cmd.output().await.ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if out.status.success() {
        Some(if stdout.is_empty() { stderr } else { stdout })
    } else {
        None
    }
}

pub async fn run_doctor(
    custom_adb_path: Option<&str>,
    custom_android_home: Option<&str>,
) -> DoctorReport {
    let mut checks = Vec::new();

    let node_ver = check_command("node", &["--version"]).await;
    checks.push(DoctorCheck {
        name: "Node.js".into(),
        ok: node_ver.is_some(),
        version_or_path: node_ver.unwrap_or_else(|| "Not found".into()),
        hint: "Required by Appium 2 server runtime".into(),
    });

    let java_ver = check_command("java", &["-version"]).await.map(|s| {
        s.lines().next().unwrap_or("Java detected").to_string()
    });
    checks.push(DoctorCheck {
        name: "Java JDK".into(),
        ok: java_ver.is_some(),
        version_or_path: java_ver.unwrap_or_else(|| "Not found".into()),
        hint: "Required for Android build tools and Appium UiAutomator2 signing".into(),
    });

    let android_sdk = custom_android_home
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .or_else(|| std::env::var("ANDROID_HOME").ok().filter(|s| !s.is_empty()))
        .or_else(|| std::env::var("ANDROID_SDK_ROOT").ok().filter(|s| !s.is_empty()));
    let android_sdk_ok = android_sdk.as_ref().is_some_and(|p| Path::new(p).exists());
    checks.push(DoctorCheck {
        name: "ANDROID_HOME".into(),
        ok: android_sdk_ok,
        version_or_path: android_sdk.clone().unwrap_or_else(|| "Unset".into()),
        hint: "Set ANDROID_HOME or configure Android SDK path in Settings".into(),
    });

    let sdk_adb = android_sdk.as_ref().and_then(|sdk| {
        let exe = if cfg!(windows) { "adb.exe" } else { "adb" };
        let p = Path::new(sdk).join("platform-tools").join(exe);
        p.exists().then(|| p.to_string_lossy().to_string())
    });

    let adb_bin = custom_adb_path
        .filter(|s| !s.trim().is_empty() && Path::new(s).exists())
        .map(|s| s.to_string())
        .or(sdk_adb)
        .or_else(resolve_adb_path_sync);
    let adb_ok = adb_bin.is_some();
    checks.push(DoctorCheck {
        name: "Android Debug Bridge (adb)".into(),
        ok: adb_ok,
        version_or_path: adb_bin.unwrap_or_else(|| "Not found".into()),
        hint: "Install Android SDK Platform-Tools and ensure adb is on PATH".into(),
    });

    let appium_bin = resolve_appium_binary();
    let appium_ver = if let Some(bin) = &appium_bin {
        check_command(bin, &["--version"]).await
    } else {
        None
    };
    let appium_ok = appium_ver.is_some();
    checks.push(DoctorCheck {
        name: "Appium 2 Server".into(),
        ok: appium_ok,
        version_or_path: appium_ver.unwrap_or_else(|| "Not installed".into()),
        hint: "Run: npm install -g appium".into(),
    });

    let uia2_ok = if let Some(bin) = &appium_bin {
        check_command(bin, &["driver", "list", "--installed"])
            .await
            .is_some_and(|out| out.to_lowercase().contains("uiautomator2"))
    } else {
        false
    };
    checks.push(DoctorCheck {
        name: "Appium UiAutomator2 Driver".into(),
        ok: uia2_ok,
        version_or_path: if uia2_ok {
            "Installed".into()
        } else {
            "Not detected".into()
        },
        hint: "Run: appium driver install uiautomator2".into(),
    });

    checks.push(DoctorCheck {
        name: "TARA Virtual Android Simulator".into(),
        ok: true,
        version_or_path: "Built-in (v1.0)".into(),
        hint: "Always ready for offline UI inspection and automated test dry-runs".into(),
    });

    DoctorReport {
        ready_for_local_appium: adb_ok && appium_ok && uia2_ok,
        ready_for_virtual_simulator: true,
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn doctor_reports_virtual_simulator_ready() {
        let report = run_doctor(None, None).await;
        assert!(report.ready_for_virtual_simulator);
        assert!(report.checks.iter().any(|c| c.name == "Node.js"));
        assert!(report
            .checks
            .iter()
            .any(|c| c.name == "TARA Virtual Android Simulator" && c.ok));
    }
}
