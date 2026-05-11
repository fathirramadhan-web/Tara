use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LocatorStrategy {
    AccessibilityId,
    Id,
    Xpath,
    ClassName,
    AndroidUiautomator,
    CssSelector,
    RepoRef,
}

impl LocatorStrategy {
    pub fn as_w3c_using(&self) -> &'static str {
        match self {
            LocatorStrategy::AccessibilityId => "accessibility id",
            LocatorStrategy::Id => "id",
            LocatorStrategy::Xpath => "xpath",
            LocatorStrategy::ClassName => "class name",
            LocatorStrategy::AndroidUiautomator => "-android uiautomator",
            LocatorStrategy::CssSelector => "css selector",
            LocatorStrategy::RepoRef => "repo_ref",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SwipeDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum StepAction {
    Tap {
        strategy: LocatorStrategy,
        selector: String,
    },
    TapCoordinates {
        x: i32,
        y: i32,
    },
    DoubleTap {
        strategy: LocatorStrategy,
        selector: String,
    },
    LongPress {
        strategy: LocatorStrategy,
        selector: String,
        #[serde(default = "default_long_press_ms")]
        duration_ms: u64,
    },
    TypeText {
        strategy: LocatorStrategy,
        selector: String,
        text: String,
        #[serde(default)]
        clear_first: bool,
    },
    ClearText {
        strategy: LocatorStrategy,
        selector: String,
    },
    Swipe {
        direction: SwipeDirection,
        #[serde(default = "default_swipe_distance")]
        percent: f64,
        #[serde(default = "default_swipe_duration_ms")]
        duration_ms: u64,
    },
    ScrollToText {
        text: String,
    },
    PressKeycode {
        keycode: i32,
    },
    HideKeyboard,
    LaunchApp {
        #[serde(default)]
        app_id: Option<String>,
    },
    TerminateApp {
        app_id: String,
    },
    BackgroundApp {
        seconds: u64,
    },
    SwitchContext {
        context_name: String,
    },
    OpenUrl {
        url: String,
    },
    DeepLink {
        url: String,
        package_name: String,
    },
    WaitForVisible {
        strategy: LocatorStrategy,
        selector: String,
        #[serde(default = "default_wait_ms")]
        timeout_ms: u64,
    },
    WaitForGone {
        strategy: LocatorStrategy,
        selector: String,
        #[serde(default = "default_wait_ms")]
        timeout_ms: u64,
    },
    Sleep {
        ms: u64,
    },
    TakeScreenshot {
        #[serde(default)]
        label: Option<String>,
    },
    ExecuteMobileCommand {
        command: String,
        #[serde(default)]
        args: Value,
    },
    AssertVisible {
        strategy: LocatorStrategy,
        selector: String,
    },
    AssertNotVisible {
        strategy: LocatorStrategy,
        selector: String,
    },
    AssertTextEquals {
        strategy: LocatorStrategy,
        selector: String,
        expected: String,
    },
    AssertTextContains {
        strategy: LocatorStrategy,
        selector: String,
        expected: String,
    },
    AssertAttributeEquals {
        strategy: LocatorStrategy,
        selector: String,
        attribute: String,
        expected: String,
    },
    AssertElementCount {
        strategy: LocatorStrategy,
        selector: String,
        expected_count: usize,
    },
    AssertContext {
        expected_prefix: String,
    },
}

fn default_long_press_ms() -> u64 {
    800
}
fn default_swipe_distance() -> f64 {
    0.65
}
fn default_swipe_duration_ms() -> u64 {
    450
}
fn default_wait_ms() -> u64 {
    8_000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestStep {
    pub id: String,
    pub name: String,
    pub action: StepAction,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub continue_on_fail: bool,
    #[serde(default)]
    pub screenshot_after: bool,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub app_package: String,
    pub app_activity: String,
    pub platform: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub app_package: String,
    #[serde(default)]
    pub app_activity: String,
    #[serde(default = "default_platform")]
    pub platform: String,
}

fn default_platform() -> String {
    "Android".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestSuite {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub description: String,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateSuiteRequest {
    pub project_id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestCase {
    pub id: String,
    pub suite_id: String,
    pub name: String,
    pub description: String,
    pub priority: String,
    pub tags: Vec<String>,
    pub retry_count: u32,
    pub timeout_ms: u64,
    pub steps: Vec<TestStep>,
    pub dataset: Vec<HashMap<String, String>>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertTestCaseRequest {
    pub suite_id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_priority")]
    pub priority: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub retry_count: u32,
    #[serde(default = "default_case_timeout_ms")]
    pub timeout_ms: u64,
    #[serde(default)]
    pub steps: Vec<TestStep>,
    #[serde(default)]
    pub dataset: Vec<HashMap<String, String>>,
}

fn default_priority() -> String {
    "high".to_string()
}

fn default_case_timeout_ms() -> u64 {
    60_000
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocatorEntry {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub screen: String,
    pub strategy: LocatorStrategy,
    pub selector: String,
    pub fallback_selectors: Vec<LocatorCandidate>,
    pub notes: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocatorCandidate {
    pub strategy: LocatorStrategy,
    pub selector: String,
    pub score: u8,
    pub reason: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertLocatorRequest {
    pub project_id: String,
    pub name: String,
    #[serde(default)]
    pub screen: String,
    pub strategy: LocatorStrategy,
    pub selector: String,
    #[serde(default)]
    pub fallback_selectors: Vec<LocatorCandidate>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentProfile {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub variables: HashMap<String, String>,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertEnvironmentRequest {
    pub project_id: String,
    pub name: String,
    #[serde(default)]
    pub variables: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    VirtualSimulator,
    LocalAppium,
    BrowserStack,
    SauceLabs,
    LambdaTest,
    RemoteGrid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionProfile {
    pub id: String,
    pub name: String,
    pub provider: ProviderKind,
    pub server_url: String,
    pub username: String,
    pub access_key: String,
    pub capabilities: Value,
    pub record_video: bool,
    pub screenshot_on_fail: bool,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct UpsertExecutionProfileRequest {
    pub name: String,
    pub provider: ProviderKind,
    pub server_url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub access_key: String,
    #[serde(default)]
    pub capabilities: Value,
    #[serde(default)]
    pub record_video: bool,
    #[serde(default = "default_true")]
    pub screenshot_on_fail: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RunStatus {
    Queued,
    Running,
    Passed,
    Failed,
    Partial,
    Aborted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepResult {
    pub step_id: String,
    pub step_name: String,
    pub action_type: String,
    pub status: RunStatus,
    pub duration_ms: u64,
    pub message: String,
    pub screenshot_path: Option<String>,
    pub xml_snapshot_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestRunItem {
    pub id: String,
    pub run_id: String,
    pub test_case_id: String,
    pub test_case_name: String,
    pub device_udid: String,
    pub data_row_index: Option<usize>,
    pub attempt: u32,
    pub status: RunStatus,
    pub duration_ms: u64,
    pub error_message: Option<String>,
    pub video_path: Option<String>,
    pub step_results: Vec<StepResult>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestRun {
    pub id: String,
    pub project_id: String,
    pub suite_id: Option<String>,
    pub execution_profile_id: String,
    pub environment_id: Option<String>,
    pub trigger: String,
    pub status: RunStatus,
    pub parallel_workers: usize,
    pub total_cases: usize,
    pub passed_cases: usize,
    pub failed_cases: usize,
    pub duration_ms: u64,
    pub device_udids: Vec<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
    #[serde(default)]
    pub items: Vec<TestRunItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApkArtifact {
    pub id: String,
    pub filename: String,
    pub file_path: String,
    pub file_size_bytes: u64,
    pub package_name: String,
    pub version_name: String,
    pub uploaded_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub udid: String,
    pub state: String,
    pub model: String,
    pub manufacturer: String,
    pub android_version: String,
    pub api_level: String,
    pub resolution: String,
    pub battery_level: Option<u8>,
    pub is_emulator: bool,
    pub is_virtual: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppiumServerConfig {
    pub id: String,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub base_path: String,
    pub relaxed_security: bool,
    pub allow_cors: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppiumServerStatus {
    pub config: AppiumServerConfig,
    pub running: bool,
    pub pid: Option<u32>,
    pub started_at: Option<String>,
    pub url: String,
    pub recent_logs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorCheck {
    pub name: String,
    pub ok: bool,
    pub version_or_path: String,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorReport {
    pub ready_for_local_appium: bool,
    pub ready_for_virtual_simulator: bool,
    pub checks: Vec<DoctorCheck>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum LiveEvent {
    RunUpdated {
        run: TestRun,
    },
    RunLog {
        run_id: String,
        case_id: String,
        device_udid: String,
        level: String,
        message: String,
        timestamp: String,
    },
    StepUpdate {
        run_id: String,
        item_id: String,
        step_result: StepResult,
    },
    AppiumLog {
        server_id: String,
        line: String,
        timestamp: String,
    },
    LogcatLine {
        udid: String,
        line: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlTestSuiteFile {
    pub suite_name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub app_package: String,
    #[serde(default)]
    pub app_activity: String,
    pub test_cases: Vec<YamlTestCase>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YamlTestCase {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_priority")]
    pub priority: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub retry_count: u32,
    #[serde(default = "default_case_timeout_ms")]
    pub timeout_ms: u64,
    pub steps: Vec<TestStep>,
    #[serde(default)]
    pub dataset: Vec<HashMap<String, String>>,
}
