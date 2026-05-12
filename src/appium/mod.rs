pub mod capabilities;
pub mod client;
pub mod simulator;

use crate::error::TaraResult;
use crate::models::{LocatorStrategy, SwipeDirection};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElementRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[async_trait]
pub trait DriverSession: Send + Sync {
    fn session_id(&self) -> &str;
    fn device_udid(&self) -> &str;
    async fn find_element(&self, strategy: &LocatorStrategy, selector: &str) -> TaraResult<String>;
    async fn find_elements(
        &self,
        strategy: &LocatorStrategy,
        selector: &str,
    ) -> TaraResult<Vec<String>>;
    async fn click_element(&self, element_id: &str) -> TaraResult<()>;
    async fn send_keys(&self, element_id: &str, text: &str) -> TaraResult<()>;
    async fn clear_element(&self, element_id: &str) -> TaraResult<()>;
    async fn get_element_text(&self, element_id: &str) -> TaraResult<String>;
    async fn get_element_attribute(
        &self,
        element_id: &str,
        attribute: &str,
    ) -> TaraResult<Option<String>>;
    async fn is_element_displayed(&self, element_id: &str) -> TaraResult<bool>;
    async fn get_element_rect(&self, element_id: &str) -> TaraResult<ElementRect>;
    async fn tap_coordinates(&self, x: i32, y: i32) -> TaraResult<()>;
    async fn double_tap_element(&self, element_id: &str) -> TaraResult<()>;
    async fn long_press_element(&self, element_id: &str, duration_ms: u64) -> TaraResult<()>;
    async fn swipe(
        &self,
        direction: &SwipeDirection,
        percent: f64,
        duration_ms: u64,
    ) -> TaraResult<()>;
    async fn press_keycode(&self, keycode: i32) -> TaraResult<()>;
    async fn hide_keyboard(&self) -> TaraResult<()>;
    async fn launch_app(&self, app_id: Option<&str>) -> TaraResult<()>;
    async fn terminate_app(&self, app_id: &str) -> TaraResult<()>;
    async fn background_app(&self, seconds: u64) -> TaraResult<()>;
    async fn get_contexts(&self) -> TaraResult<Vec<String>>;
    async fn get_current_context(&self) -> TaraResult<String>;
    async fn switch_context(&self, context_name: &str) -> TaraResult<()>;
    async fn open_url(&self, url: &str) -> TaraResult<()>;
    async fn deep_link(&self, url: &str, package_name: &str) -> TaraResult<()>;
    async fn execute_mobile_command(&self, command: &str, args: Value) -> TaraResult<Value>;
    async fn page_source(&self) -> TaraResult<String>;
    async fn screenshot_png(&self) -> TaraResult<Vec<u8>>;
    async fn window_size(&self) -> TaraResult<(u32, u32)>;
    async fn start_recording_screen(&self) -> TaraResult<()>;
    async fn stop_recording_screen(&self) -> TaraResult<Option<Vec<u8>>>;
    async fn quit(&self) -> TaraResult<()>;
}
