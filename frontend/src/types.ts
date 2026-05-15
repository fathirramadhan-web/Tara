export type LocatorStrategy =
  | 'accessibility_id'
  | 'id'
  | 'xpath'
  | 'class_name'
  | 'android_uiautomator'
  | 'css_selector'
  | 'repo_ref';

export type SwipeDirection = 'up' | 'down' | 'left' | 'right';

export type StepAction =
  | { type: 'tap'; strategy: LocatorStrategy; selector: string }
  | { type: 'tap_coordinates'; x: number; y: number }
  | { type: 'double_tap'; strategy: LocatorStrategy; selector: string }
  | { type: 'long_press'; strategy: LocatorStrategy; selector: string; duration_ms: number }
  | { type: 'type_text'; strategy: LocatorStrategy; selector: string; text: string; clear_first: boolean }
  | { type: 'clear_text'; strategy: LocatorStrategy; selector: string }
  | { type: 'swipe'; direction: SwipeDirection; percent: number; duration_ms: number }
  | { type: 'scroll_to_text'; text: string }
  | { type: 'press_keycode'; keycode: number }
  | { type: 'hide_keyboard' }
  | { type: 'launch_app'; app_id?: string | null }
  | { type: 'terminate_app'; app_id: string }
  | { type: 'background_app'; seconds: number }
  | { type: 'switch_context'; context_name: string }
  | { type: 'open_url'; url: string }
  | { type: 'deep_link'; url: string; package_name: string }
  | { type: 'wait_for_visible'; strategy: LocatorStrategy; selector: string; timeout_ms: number }
  | { type: 'wait_for_gone'; strategy: LocatorStrategy; selector: string; timeout_ms: number }
  | { type: 'sleep'; ms: number }
  | { type: 'take_screenshot'; label?: string | null }
  | { type: 'execute_mobile_command'; command: string; args: Record<string, unknown> }
  | { type: 'assert_visible'; strategy: LocatorStrategy; selector: string }
  | { type: 'assert_not_visible'; strategy: LocatorStrategy; selector: string }
  | { type: 'assert_text_equals'; strategy: LocatorStrategy; selector: string; expected: string }
  | { type: 'assert_text_contains'; strategy: LocatorStrategy; selector: string; expected: string }
  | { type: 'assert_attribute_equals'; strategy: LocatorStrategy; selector: string; attribute: string; expected: string }
  | { type: 'assert_element_count'; strategy: LocatorStrategy; selector: string; expected_count: number }
  | { type: 'assert_context'; expected_prefix: string };

export interface TestStep {
  id: string;
  name: string;
  action: StepAction;
  disabled: boolean;
  continue_on_fail: boolean;
  screenshot_after: boolean;
  timeout_ms?: number | null;
}

export interface Project {
  id: string;
  name: string;
  description: string;
  app_package: string;
  app_activity: string;
  platform: string;
  created_at: string;
  updated_at: string;
}

export interface TestSuite {
  id: string;
  project_id: string;
  name: string;
  description: string;
  tags: string[];
  created_at: string;
  updated_at: string;
}

export interface TestCase {
  id: string;
  suite_id: string;
  name: string;
  description: string;
  priority: string;
  tags: string[];
  retry_count: number;
  timeout_ms: number;
  steps: TestStep[];
  dataset: Record<string, string>[];
  created_at: string;
  updated_at: string;
}

export interface LocatorCandidate {
  strategy: LocatorStrategy;
  selector: string;
  score: number;
  reason: string;
}

export interface LocatorEntry {
  id: string;
  project_id: string;
  name: string;
  screen: string;
  strategy: LocatorStrategy;
  selector: string;
  fallback_selectors: LocatorCandidate[];
  notes: string;
  updated_at: string;
}

export interface EnvironmentProfile {
  id: string;
  project_id: string;
  name: string;
  variables: Record<string, string>;
  updated_at: string;
}

export type ProviderKind =
  | 'virtual_simulator'
  | 'local_appium'
  | 'browser_stack'
  | 'sauce_labs'
  | 'lambda_test'
  | 'remote_grid';

export interface ExecutionProfile {
  id: string;
  name: string;
  provider: ProviderKind;
  server_url: string;
  username: string;
  access_key: string;
  capabilities: Record<string, unknown>;
  record_video: boolean;
  screenshot_on_fail: boolean;
  updated_at: string;
}

export type RunStatus = 'queued' | 'running' | 'passed' | 'failed' | 'partial' | 'aborted';

export interface StepResult {
  step_id: string;
  step_name: string;
  action_type: string;
  status: RunStatus;
  duration_ms: number;
  message: string;
  screenshot_path?: string | null;
  xml_snapshot_path?: string | null;
}

export interface TestRunItem {
  id: string;
  run_id: string;
  test_case_id: string;
  test_case_name: string;
  device_udid: string;
  data_row_index?: number | null;
  attempt: number;
  status: RunStatus;
  duration_ms: number;
  error_message?: string | null;
  video_path?: string | null;
  step_results: StepResult[];
  started_at: string;
  finished_at?: string | null;
}

export interface TestRun {
  id: string;
  project_id: string;
  suite_id?: string | null;
  execution_profile_id: string;
  environment_id?: string | null;
  trigger: string;
  status: RunStatus;
  parallel_workers: number;
  total_cases: number;
  passed_cases: number;
  failed_cases: number;
  duration_ms: number;
  device_udids: string[];
  started_at: string;
  finished_at?: string | null;
  items: TestRunItem[];
}

export interface DeviceInfo {
  udid: string;
  state: string;
  model: string;
  manufacturer: string;
  android_version: string;
  api_level: string;
  resolution: string;
  battery_level?: number | null;
  is_emulator: boolean;
  is_virtual: boolean;
}

export interface ApkArtifact {
  id: string;
  filename: string;
  file_path: string;
  file_size_bytes: number;
  package_name: string;
  version_name: string;
  uploaded_at: string;
}

export interface AppiumServerConfig {
  id: string;
  name: string;
  host: string;
  port: number;
  base_path: string;
  relaxed_security: boolean;
  allow_cors: boolean;
}

export interface AppiumServerStatus {
  config: AppiumServerConfig;
  running: boolean;
  pid?: number | null;
  started_at?: string | null;
  url: string;
  recent_logs: string[];
}

export interface DoctorCheck {
  name: string;
  ok: boolean;
  version_or_path: string;
  hint: string;
}

export interface DoctorReport {
  ready_for_local_appium: boolean;
  ready_for_virtual_simulator: boolean;
  checks: DoctorCheck[];
}

export interface Bounds {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

export interface UiNode {
  node_id: string;
  tag: string;
  class_name: string;
  package_name: string;
  text: string;
  resource_id: string;
  content_desc: string;
  clickable: boolean;
  enabled: boolean;
  scrollable: boolean;
  bounds?: Bounds | null;
  xpath: string;
  candidates: LocatorCandidate[];
  attributes: Record<string, string>;
  children: UiNode[];
}

export interface InspectorSnapshot {
  screen_width: number;
  screen_height: number;
  total_nodes: number;
  root: UiNode;
}

export interface InspectorSnapshotPayload {
  screenshot_base64: string;
  page_source: string;
  parsed: InspectorSnapshot;
  contexts: string[];
  current_context: string;
}

export interface AnalyticsSummary {
  total_projects: number;
  total_suites: number;
  total_cases: number;
  total_locators: number;
  total_runs: number;
  pass_rate_percent: number;
  avg_duration_ms: number;
  recent_runs: TestRun[];
  flaky_cases: { test_case_name: string; failures: number; total_executions: number }[];
}

export interface SettingsPayload {
  adb_path: string;
  android_home: string;
  appium_path: string;
}

export type LiveEvent =
  | { event: 'run_updated'; run: TestRun }
  | { event: 'run_log'; run_id: string; case_id: string; device_udid: string; level: string; message: string; timestamp: string }
  | { event: 'step_update'; run_id: string; item_id: string; step_result: StepResult }
  | { event: 'appium_log'; server_id: string; line: string; timestamp: string }
  | { event: 'logcat_line'; udid: string; line: string };
