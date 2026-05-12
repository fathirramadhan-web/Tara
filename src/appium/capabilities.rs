use crate::models::{ExecutionProfile, Project, ProviderKind};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

pub fn interpolate_template(input: &str, vars: &HashMap<String, String>) -> String {
    let mut out = input.to_string();
    for (k, v) in vars {
        let token = format!("{{{{{k}}}}}");
        if out.contains(&token) {
            out = out.replace(&token, v);
        }
    }
    out
}

pub fn interpolate_json(val: &Value, vars: &HashMap<String, String>) -> Value {
    match val {
        Value::String(s) => Value::String(interpolate_template(s, vars)),
        Value::Array(arr) => Value::Array(arr.iter().map(|v| interpolate_json(v, vars)).collect()),
        Value::Object(obj) => {
            let mut next = Map::new();
            for (k, v) in obj {
                next.insert(k.clone(), interpolate_json(v, vars));
            }
            Value::Object(next)
        }
        other => other.clone(),
    }
}

pub fn build_w3c_capabilities(
    profile: &ExecutionProfile,
    project: Option<&Project>,
    device_udid: Option<&str>,
    vars: &HashMap<String, String>,
) -> Value {
    let mut base = match interpolate_json(&profile.capabilities, vars) {
        Value::Object(m) => m,
        _ => Map::new(),
    };

    base.entry("platformName".to_string())
        .or_insert_with(|| json!("Android"));
    base.entry("appium:automationName".to_string())
        .or_insert_with(|| json!("UiAutomator2"));

    if let Some(udid) = device_udid
        && !udid.trim().is_empty()
        && profile.provider == ProviderKind::LocalAppium
    {
        base.insert("appium:udid".to_string(), json!(udid));
        base.entry("appium:deviceName".to_string())
            .or_insert_with(|| json!(udid));
    }

    if let Some(proj) = project {
        if !proj.app_package.trim().is_empty() {
            base.entry("appium:appPackage".to_string())
                .or_insert_with(|| json!(proj.app_package));
        }
        if !proj.app_activity.trim().is_empty() {
            base.entry("appium:appActivity".to_string())
                .or_insert_with(|| json!(proj.app_activity));
        }
    }

    match profile.provider {
        ProviderKind::BrowserStack => {
            let user = interpolate_template(&profile.username, vars);
            let key = interpolate_template(&profile.access_key, vars);
            let entry = base
                .entry("bstack:options".to_string())
                .or_insert_with(|| json!({}));
            if let Value::Object(opts) = entry {
                if !user.is_empty() {
                    opts.entry("userName".to_string())
                        .or_insert_with(|| json!(user));
                }
                if !key.is_empty() {
                    opts.entry("accessKey".to_string())
                        .or_insert_with(|| json!(key));
                }
            }
        }
        ProviderKind::SauceLabs => {
            let user = interpolate_template(&profile.username, vars);
            let key = interpolate_template(&profile.access_key, vars);
            let entry = base
                .entry("sauce:options".to_string())
                .or_insert_with(|| json!({}));
            if let Value::Object(opts) = entry {
                if !user.is_empty() {
                    opts.entry("username".to_string())
                        .or_insert_with(|| json!(user));
                }
                if !key.is_empty() {
                    opts.entry("accessKey".to_string())
                        .or_insert_with(|| json!(key));
                }
            }
        }
        ProviderKind::LambdaTest => {
            let user = interpolate_template(&profile.username, vars);
            let key = interpolate_template(&profile.access_key, vars);
            let entry = base
                .entry("lt:options".to_string())
                .or_insert_with(|| json!({}));
            if let Value::Object(opts) = entry {
                if !user.is_empty() {
                    opts.entry("user".to_string()).or_insert_with(|| json!(user));
                }
                if !key.is_empty() {
                    opts.entry("accessKey".to_string())
                        .or_insert_with(|| json!(key));
                }
            }
        }
        ProviderKind::VirtualSimulator | ProviderKind::LocalAppium | ProviderKind::RemoteGrid => {}
    }

    json!({
        "capabilities": {
            "alwaysMatch": Value::Object(base),
            "firstMatch": [{}]
        }
    })
}

pub fn build_server_url(profile: &ExecutionProfile, vars: &HashMap<String, String>) -> String {
    let raw = interpolate_template(&profile.server_url, vars)
        .trim_end_matches('/')
        .to_string();
    let user = interpolate_template(&profile.username, vars);
    let key = interpolate_template(&profile.access_key, vars);
    if !user.is_empty() && !key.is_empty() && raw.starts_with("https://") && !raw.contains('@') {
        return raw.replacen("https://", &format!("https://{user}:{key}@"), 1);
    }
    if !user.is_empty() && !key.is_empty() && raw.starts_with("http://") && !raw.contains('@') {
        return raw.replacen("http://", &format!("http://{user}:{key}@"), 1);
    }
    raw
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_w3c_capabilities_and_interpolates_variables() {
        let profile = ExecutionProfile {
            id: "p1".into(),
            name: "BS".into(),
            provider: ProviderKind::BrowserStack,
            server_url: "https://hub-cloud.browserstack.com/wd/hub".into(),
            username: "{{BS_USER}}".into(),
            access_key: "{{BS_KEY}}".into(),
            capabilities: json!({
                "appium:app": "{{APP_URL}}"
            }),
            record_video: true,
            screenshot_on_fail: true,
            updated_at: String::new(),
        };
        let mut vars = HashMap::new();
        vars.insert("BS_USER".into(), "alice".into());
        vars.insert("BS_KEY".into(), "secret".into());
        vars.insert("APP_URL".into(), "bs://123".into());

        let caps = build_w3c_capabilities(&profile, None, None, &vars);
        let always = &caps["capabilities"]["alwaysMatch"];
        assert_eq!(always["appium:app"], "bs://123");
        assert_eq!(always["bstack:options"]["userName"], "alice");
        assert_eq!(always["bstack:options"]["accessKey"], "secret");
        assert_eq!(
            build_server_url(&profile, &vars),
            "https://alice:secret@hub-cloud.browserstack.com/wd/hub"
        );
    }
}
