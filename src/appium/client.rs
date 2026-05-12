use crate::appium::{DriverSession, ElementRect};
use crate::error::{TaraError, TaraResult};
use crate::models::{LocatorStrategy, SwipeDirection};
use async_trait::async_trait;
use base64::Engine;
use reqwest::Client;
use serde_json::{Value, json};
use std::time::Duration;

const W3C_ELEMENT_KEY: &str = "element-6066-11e4-a52e-4f735466cecf";

pub struct AppiumHttpSession {
    client: Client,
    base_url: String,
    session_id: String,
    device_udid: String,
    app_package: Option<String>,
}

impl AppiumHttpSession {
    pub async fn connect(
        server_url: &str,
        capabilities_payload: Value,
        device_udid: String,
        app_package: Option<String>,
    ) -> TaraResult<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(90))
            .build()
            .map_err(|e| TaraError::WebDriver(e.to_string()))?;

        let base_url = server_url.trim_end_matches('/').to_string();
        let url = format!("{base_url}/session");
        let resp = client
            .post(&url)
            .json(&capabilities_payload)
            .send()
            .await
            .map_err(|e| TaraError::WebDriver(format!("Failed connecting to {url}: {e}")))?;

        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .map_err(|e| TaraError::WebDriver(format!("Invalid Appium session JSON: {e}")))?;

        if !status.is_success() {
            return Err(TaraError::WebDriver(Self::extract_wd_error(&body)));
        }

        let session_id = body["value"]["sessionId"]
            .as_str()
            .or_else(|| body["sessionId"].as_str())
            .ok_or_else(|| TaraError::WebDriver("Appium did not return a sessionId".into()))?
            .to_string();

        Ok(Self {
            client,
            base_url,
            session_id,
            device_udid,
            app_package,
        })
    }

    pub fn from_existing(
        server_url: &str,
        session_id: String,
        device_udid: String,
        app_package: Option<String>,
    ) -> TaraResult<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .map_err(|e| TaraError::WebDriver(e.to_string()))?;
        Ok(Self {
            client,
            base_url: server_url.trim_end_matches('/').to_string(),
            session_id,
            device_udid,
            app_package,
        })
    }

    fn extract_wd_error(body: &Value) -> String {
        let err = body["value"]["error"]
            .as_str()
            .unwrap_or("webdriver_error");
        let msg = body["value"]["message"]
            .as_str()
            .or_else(|| body["message"].as_str())
            .unwrap_or("Unknown WebDriver error");
        format!("{err}: {msg}")
    }

    fn extract_element_id(v: &Value) -> Option<String> {
        v.get(W3C_ELEMENT_KEY)
            .and_then(|s| s.as_str())
            .or_else(|| v.get("ELEMENT").and_then(|s| s.as_str()))
            .map(|s| s.to_string())
    }

    async fn wd_get(&self, path: &str) -> TaraResult<Value> {
        let url = format!("{}/session/{}{}", self.base_url, self.session_id, path);
        let resp = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| TaraError::WebDriver(e.to_string()))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .map_err(|e| TaraError::WebDriver(e.to_string()))?;
        if !status.is_success() {
            return Err(TaraError::WebDriver(Self::extract_wd_error(&body)));
        }
        Ok(body["value"].clone())
    }

    async fn wd_post(&self, path: &str, payload: Value) -> TaraResult<Value> {
        let url = format!("{}/session/{}{}", self.base_url, self.session_id, path);
        let resp = self
            .client
            .post(&url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| TaraError::WebDriver(e.to_string()))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .map_err(|e| TaraError::WebDriver(e.to_string()))?;
        if !status.is_success() {
            return Err(TaraError::WebDriver(Self::extract_wd_error(&body)));
        }
        Ok(body["value"].clone())
    }

    async fn wd_delete(&self, path: &str) -> TaraResult<Value> {
        let url = format!("{}/session/{}{}", self.base_url, self.session_id, path);
        let resp = self
            .client
            .delete(&url)
            .send()
            .await
            .map_err(|e| TaraError::WebDriver(e.to_string()))?;
        let status = resp.status();
        let body: Value = resp
            .json()
            .await
            .map_err(|e| TaraError::WebDriver(e.to_string()))?;
        if !status.is_success() {
            return Err(TaraError::WebDriver(Self::extract_wd_error(&body)));
        }
        Ok(body["value"].clone())
    }
}

#[async_trait]
impl DriverSession for AppiumHttpSession {
    fn session_id(&self) -> &str {
        &self.session_id
    }

    fn device_udid(&self) -> &str {
        &self.device_udid
    }

    async fn find_element(&self, strategy: &LocatorStrategy, selector: &str) -> TaraResult<String> {
        let val = self
            .wd_post(
                "/element",
                json!({
                    "using": strategy.as_w3c_using(),
                    "value": selector,
                }),
            )
            .await?;
        Self::extract_element_id(&val).ok_or_else(|| {
            TaraError::WebDriver(format!("Element not found: {} -> {selector}", strategy.as_w3c_using()))
        })
    }

    async fn find_elements(
        &self,
        strategy: &LocatorStrategy,
        selector: &str,
    ) -> TaraResult<Vec<String>> {
        let val = self
            .wd_post(
                "/elements",
                json!({
                    "using": strategy.as_w3c_using(),
                    "value": selector,
                }),
            )
            .await?;
        let arr = val.as_array().cloned().unwrap_or_default();
        Ok(arr.iter().filter_map(Self::extract_element_id).collect())
    }

    async fn click_element(&self, element_id: &str) -> TaraResult<()> {
        let encoded = urlencoding::encode(element_id);
        self.wd_post(&format!("/element/{encoded}/click"), json!({}))
            .await?;
        Ok(())
    }

    async fn send_keys(&self, element_id: &str, text: &str) -> TaraResult<()> {
        let encoded = urlencoding::encode(element_id);
        let chars: Vec<String> = text.chars().map(|c| c.to_string()).collect();
        self.wd_post(
            &format!("/element/{encoded}/value"),
            json!({
                "text": text,
                "value": chars
            }),
        )
        .await?;
        Ok(())
    }

    async fn clear_element(&self, element_id: &str) -> TaraResult<()> {
        let encoded = urlencoding::encode(element_id);
        self.wd_post(&format!("/element/{encoded}/clear"), json!({}))
            .await?;
        Ok(())
    }

    async fn get_element_text(&self, element_id: &str) -> TaraResult<String> {
        let encoded = urlencoding::encode(element_id);
        let val = self.wd_get(&format!("/element/{encoded}/text")).await?;
        Ok(val.as_str().unwrap_or_default().to_string())
    }

    async fn get_element_attribute(
        &self,
        element_id: &str,
        attribute: &str,
    ) -> TaraResult<Option<String>> {
        let encoded = urlencoding::encode(element_id);
        let attr = urlencoding::encode(attribute);
        let val = self
            .wd_get(&format!("/element/{encoded}/attribute/{attr}"))
            .await?;
        Ok(val.as_str().map(|s| s.to_string()))
    }

    async fn is_element_displayed(&self, element_id: &str) -> TaraResult<bool> {
        let encoded = urlencoding::encode(element_id);
        let val = self
            .wd_get(&format!("/element/{encoded}/displayed"))
            .await?;
        Ok(val.as_bool().unwrap_or(false))
    }

    async fn get_element_rect(&self, element_id: &str) -> TaraResult<ElementRect> {
        let encoded = urlencoding::encode(element_id);
        let val = self.wd_get(&format!("/element/{encoded}/rect")).await?;
        Ok(ElementRect {
            x: val["x"].as_i64().unwrap_or(0) as i32,
            y: val["y"].as_i64().unwrap_or(0) as i32,
            width: val["width"].as_i64().unwrap_or(100) as i32,
            height: val["height"].as_i64().unwrap_or(50) as i32,
        })
    }

    async fn tap_coordinates(&self, x: i32, y: i32) -> TaraResult<()> {
        self.wd_post(
            "/actions",
            json!({
                "actions": [{
                    "type": "pointer",
                    "id": "finger1",
                    "parameters": { "pointerType": "touch" },
                    "actions": [
                        { "type": "pointerMove", "duration": 0, "x": x, "y": y },
                        { "type": "pointerDown", "button": 0 },
                        { "type": "pause", "duration": 80 },
                        { "type": "pointerUp", "button": 0 }
                    ]
                }]
            }),
        )
        .await?;
        Ok(())
    }

    async fn double_tap_element(&self, element_id: &str) -> TaraResult<()> {
        let rect = self.get_element_rect(element_id).await?;
        let cx = rect.x + rect.width / 2;
        let cy = rect.y + rect.height / 2;
        self.wd_post(
            "/actions",
            json!({
                "actions": [{
                    "type": "pointer",
                    "id": "finger1",
                    "parameters": { "pointerType": "touch" },
                    "actions": [
                        { "type": "pointerMove", "duration": 0, "x": cx, "y": cy },
                        { "type": "pointerDown", "button": 0 },
                        { "type": "pause", "duration": 50 },
                        { "type": "pointerUp", "button": 0 },
                        { "type": "pause", "duration": 70 },
                        { "type": "pointerDown", "button": 0 },
                        { "type": "pause", "duration": 50 },
                        { "type": "pointerUp", "button": 0 }
                    ]
                }]
            }),
        )
        .await?;
        Ok(())
    }

    async fn long_press_element(&self, element_id: &str, duration_ms: u64) -> TaraResult<()> {
        let rect = self.get_element_rect(element_id).await?;
        let cx = rect.x + rect.width / 2;
        let cy = rect.y + rect.height / 2;
        self.wd_post(
            "/actions",
            json!({
                "actions": [{
                    "type": "pointer",
                    "id": "finger1",
                    "parameters": { "pointerType": "touch" },
                    "actions": [
                        { "type": "pointerMove", "duration": 0, "x": cx, "y": cy },
                        { "type": "pointerDown", "button": 0 },
                        { "type": "pause", "duration": duration_ms },
                        { "type": "pointerUp", "button": 0 }
                    ]
                }]
            }),
        )
        .await?;
        Ok(())
    }

    async fn swipe(
        &self,
        direction: &SwipeDirection,
        percent: f64,
        duration_ms: u64,
    ) -> TaraResult<()> {
        let (w, h) = self.window_size().await.unwrap_or((1080, 1920));
        let w = w as f64;
        let h = h as f64;
        let p = percent.clamp(0.15, 0.9);
        let (sx, sy, ex, ey) = match direction {
            SwipeDirection::Up => (w * 0.5, h * (0.5 + p * 0.35), w * 0.5, h * (0.5 - p * 0.35)),
            SwipeDirection::Down => (w * 0.5, h * (0.5 - p * 0.35), w * 0.5, h * (0.5 + p * 0.35)),
            SwipeDirection::Left => (w * (0.5 + p * 0.4), h * 0.5, w * (0.5 - p * 0.4), h * 0.5),
            SwipeDirection::Right => (w * (0.5 - p * 0.4), h * 0.5, w * (0.5 + p * 0.4), h * 0.5),
        };
        self.wd_post(
            "/actions",
            json!({
                "actions": [{
                    "type": "pointer",
                    "id": "finger1",
                    "parameters": { "pointerType": "touch" },
                    "actions": [
                        { "type": "pointerMove", "duration": 0, "x": sx as i32, "y": sy as i32 },
                        { "type": "pointerDown", "button": 0 },
                        { "type": "pointerMove", "duration": duration_ms, "x": ex as i32, "y": ey as i32 },
                        { "type": "pointerUp", "button": 0 }
                    ]
                }]
            }),
        )
        .await?;
        Ok(())
    }

    async fn press_keycode(&self, keycode: i32) -> TaraResult<()> {
        self.execute_mobile_command("mobile: pressKey", json!({ "keycode": keycode }))
            .await?;
        Ok(())
    }

    async fn hide_keyboard(&self) -> TaraResult<()> {
        let _ = self
            .wd_post("/appium/device/hide_keyboard", json!({}))
            .await;
        Ok(())
    }

    async fn launch_app(&self, app_id: Option<&str>) -> TaraResult<()> {
        let target = app_id
            .map(|s| s.to_string())
            .or_else(|| self.app_package.clone());
        if let Some(pkg) = target {
            self.execute_mobile_command("mobile: activateApp", json!({ "appId": pkg }))
                .await?;
        }
        Ok(())
    }

    async fn terminate_app(&self, app_id: &str) -> TaraResult<()> {
        self.execute_mobile_command("mobile: terminateApp", json!({ "appId": app_id }))
            .await?;
        Ok(())
    }

    async fn background_app(&self, seconds: u64) -> TaraResult<()> {
        self.wd_post(
            "/appium/app/background",
            json!({ "seconds": seconds }),
        )
        .await?;
        Ok(())
    }

    async fn get_contexts(&self) -> TaraResult<Vec<String>> {
        let val = self.wd_get("/contexts").await?;
        let arr = val.as_array().cloned().unwrap_or_default();
        Ok(arr
            .into_iter()
            .filter_map(|v| v.as_str().map(|s| s.to_string()))
            .collect())
    }

    async fn get_current_context(&self) -> TaraResult<String> {
        let val = self.wd_get("/context").await?;
        Ok(val.as_str().unwrap_or("NATIVE_APP").to_string())
    }

    async fn switch_context(&self, context_name: &str) -> TaraResult<()> {
        self.wd_post("/context", json!({ "name": context_name }))
            .await?;
        Ok(())
    }

    async fn open_url(&self, url: &str) -> TaraResult<()> {
        self.wd_post("/url", json!({ "url": url })).await?;
        Ok(())
    }

    async fn deep_link(&self, url: &str, package_name: &str) -> TaraResult<()> {
        self.execute_mobile_command(
            "mobile: deepLink",
            json!({ "url": url, "package": package_name }),
        )
        .await?;
        Ok(())
    }

    async fn execute_mobile_command(&self, command: &str, args: Value) -> TaraResult<Value> {
        let args_list = if args.is_null() {
            vec![]
        } else if args.is_array() {
            args.as_array().cloned().unwrap_or_default()
        } else {
            vec![args]
        };
        self.wd_post(
            "/execute/sync",
            json!({
                "script": command,
                "args": args_list,
            }),
        )
        .await
    }

    async fn page_source(&self) -> TaraResult<String> {
        let val = self.wd_get("/source").await?;
        Ok(val.as_str().unwrap_or_default().to_string())
    }

    async fn screenshot_png(&self) -> TaraResult<Vec<u8>> {
        let val = self.wd_get("/screenshot").await?;
        let b64 = val
            .as_str()
            .ok_or_else(|| TaraError::WebDriver("Screenshot missing base64 payload".into()))?;
        base64::engine::general_purpose::STANDARD
            .decode(b64.trim())
            .map_err(|e| TaraError::WebDriver(format!("Invalid screenshot base64: {e}")))
    }

    async fn window_size(&self) -> TaraResult<(u32, u32)> {
        let val = self.wd_get("/window/rect").await?;
        let w = val["width"].as_u64().unwrap_or(1080) as u32;
        let h = val["height"].as_u64().unwrap_or(1920) as u32;
        Ok((w, h))
    }

    async fn start_recording_screen(&self) -> TaraResult<()> {
        let _ = self
            .wd_post(
                "/appium/start_recording_screen",
                json!({ "options": { "videoSize": "720x1280", "timeLimit": 180 } }),
            )
            .await;
        Ok(())
    }

    async fn stop_recording_screen(&self) -> TaraResult<Option<Vec<u8>>> {
        let val = self
            .wd_post("/appium/stop_recording_screen", json!({}))
            .await;
        match val {
            Ok(v) => {
                if let Some(b64) = v.as_str()
                    && !b64.is_empty()
                {
                    let bytes = base64::engine::general_purpose::STANDARD
                        .decode(b64.trim())
                        .map_err(|e| TaraError::WebDriver(e.to_string()))?;
                    return Ok(Some(bytes));
                }
                Ok(None)
            }
            Err(_) => Ok(None),
        }
    }

    async fn quit(&self) -> TaraResult<()> {
        let _ = self.wd_delete("").await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Json, Router,
        extract::Path,
        routing::{delete, get, post},
    };
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn appium_http_session_executes_w3c_protocol_against_mock_server() {
        let app = Router::new()
            .route(
                "/session",
                post(|| async {
                    Json(json!({ "value": { "sessionId": "sess-99", "capabilities": {} } }))
                }),
            )
            .route(
                "/session/{id}/element",
                post(|| async {
                    Json(json!({ "value": { "element-6066-11e4-a52e-4f735466cecf": "el-1" } }))
                }),
            )
            .route(
                "/session/{id}/element/{el}/click",
                post(|| async { Json(json!({ "value": null })) }),
            )
            .route(
                "/session/{id}/element/{el}/text",
                get(|| async { Json(json!({ "value": "Welcome, Tara QA" })) }),
            )
            .route(
                "/session/{id}/source",
                get(|| async { Json(json!({ "value": "<hierarchy />" })) }),
            )
            .route(
                "/session/{id}/contexts",
                get(|| async {
                    Json(json!({ "value": ["NATIVE_APP", "WEBVIEW_com.tara.shopdemo"] }))
                }),
            )
            .route(
                "/session/{id}/context",
                post(|Json(body): Json<Value>| async move {
                    Json(json!({ "value": body["name"] }))
                }),
            )
            .route(
                "/session/{id}",
                delete(|Path(_id): Path<String>| async { Json(json!({ "value": null })) }),
            );

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let session = AppiumHttpSession::connect(
            &format!("http://{addr}"),
            json!({ "capabilities": { "alwaysMatch": { "platformName": "Android" } } }),
            "emulator-5554".into(),
            Some("com.tara.shopdemo".into()),
        )
        .await
        .unwrap();

        assert_eq!(session.session_id(), "sess-99");
        let el = session
            .find_element(&LocatorStrategy::AccessibilityId, "Sign In")
            .await
            .unwrap();
        assert_eq!(el, "el-1");
        session.click_element(&el).await.unwrap();
        let text = session.get_element_text(&el).await.unwrap();
        assert_eq!(text, "Welcome, Tara QA");
        let contexts = session.get_contexts().await.unwrap();
        assert_eq!(contexts.len(), 2);
        session
            .switch_context("WEBVIEW_com.tara.shopdemo")
            .await
            .unwrap();
        assert_eq!(session.page_source().await.unwrap(), "<hierarchy />");
        session.quit().await.unwrap();
    }
}
