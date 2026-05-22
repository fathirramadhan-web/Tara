use crate::error::{TaraError, TaraResult};
use crate::models::{
    ApkArtifact, CreateProjectRequest, CreateSuiteRequest, EnvironmentProfile, ExecutionProfile,
    LocatorCandidate, LocatorEntry, LocatorStrategy, Project, ProviderKind, RunStatus, StepAction,
    StepResult, SwipeDirection, TestCase, TestRun, TestRunItem, TestStep, TestSuite,
    UpsertEnvironmentRequest, UpsertExecutionProfileRequest, UpsertLocatorRequest,
    UpsertTestCaseRequest,
};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> TaraResult<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;
            ",
        )?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.migrate()?;
        db.seed_if_empty()?;
        Ok(db)
    }

    fn with_conn<F, R>(&self, f: F) -> TaraResult<R>
    where
        F: FnOnce(&Connection) -> TaraResult<R>,
    {
        let guard = self
            .conn
            .lock()
            .map_err(|_| TaraError::Internal("Database mutex poisoned".into()))?;
        f(&guard)
    }

    fn migrate(&self) -> TaraResult<()> {
        self.with_conn(|conn| {
            conn.execute_batch(
                "
                CREATE TABLE IF NOT EXISTS projects (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    description TEXT NOT NULL,
                    app_package TEXT NOT NULL,
                    app_activity TEXT NOT NULL,
                    platform TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS test_suites (
                    id TEXT PRIMARY KEY,
                    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    name TEXT NOT NULL,
                    description TEXT NOT NULL,
                    tags_json TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS test_cases (
                    id TEXT PRIMARY KEY,
                    suite_id TEXT NOT NULL REFERENCES test_suites(id) ON DELETE CASCADE,
                    name TEXT NOT NULL,
                    description TEXT NOT NULL,
                    priority TEXT NOT NULL,
                    tags_json TEXT NOT NULL,
                    retry_count INTEGER NOT NULL,
                    timeout_ms INTEGER NOT NULL,
                    steps_json TEXT NOT NULL,
                    dataset_json TEXT NOT NULL,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS locators (
                    id TEXT PRIMARY KEY,
                    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    name TEXT NOT NULL,
                    screen TEXT NOT NULL,
                    strategy TEXT NOT NULL,
                    selector TEXT NOT NULL,
                    fallbacks_json TEXT NOT NULL,
                    notes TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS env_profiles (
                    id TEXT PRIMARY KEY,
                    project_id TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
                    name TEXT NOT NULL,
                    variables_json TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS execution_profiles (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    provider TEXT NOT NULL,
                    server_url TEXT NOT NULL,
                    username TEXT NOT NULL,
                    access_key TEXT NOT NULL,
                    capabilities_json TEXT NOT NULL,
                    record_video INTEGER NOT NULL,
                    screenshot_on_fail INTEGER NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS apk_artifacts (
                    id TEXT PRIMARY KEY,
                    filename TEXT NOT NULL,
                    file_path TEXT NOT NULL,
                    file_size_bytes INTEGER NOT NULL,
                    package_name TEXT NOT NULL,
                    version_name TEXT NOT NULL,
                    uploaded_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS test_runs (
                    id TEXT PRIMARY KEY,
                    project_id TEXT NOT NULL,
                    suite_id TEXT,
                    execution_profile_id TEXT NOT NULL,
                    environment_id TEXT,
                    trigger TEXT NOT NULL,
                    status TEXT NOT NULL,
                    parallel_workers INTEGER NOT NULL,
                    total_cases INTEGER NOT NULL,
                    passed_cases INTEGER NOT NULL,
                    failed_cases INTEGER NOT NULL,
                    duration_ms INTEGER NOT NULL,
                    device_udids_json TEXT NOT NULL,
                    started_at TEXT NOT NULL,
                    finished_at TEXT
                );

                CREATE TABLE IF NOT EXISTS test_run_items (
                    id TEXT PRIMARY KEY,
                    run_id TEXT NOT NULL REFERENCES test_runs(id) ON DELETE CASCADE,
                    test_case_id TEXT NOT NULL,
                    test_case_name TEXT NOT NULL,
                    device_udid TEXT NOT NULL,
                    data_row_index INTEGER,
                    attempt INTEGER NOT NULL,
                    status TEXT NOT NULL,
                    duration_ms INTEGER NOT NULL,
                    error_message TEXT,
                    video_path TEXT,
                    step_results_json TEXT NOT NULL,
                    started_at TEXT NOT NULL,
                    finished_at TEXT
                );

                CREATE TABLE IF NOT EXISTS app_settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                ",
            )?;
            Ok(())
        })
    }

    fn seed_if_empty(&self) -> TaraResult<()> {
        let count: i64 = self.with_conn(|conn| {
            Ok(conn.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?)
        })?;
        if count > 0 {
            return Ok(());
        }

        let now = Utc::now().to_rfc3339();
        let project = self.create_project(CreateProjectRequest {
            name: "ShopTara Mobile App".into(),
            description: "Demo Android Native & Hybrid E-Commerce application ready for Appium UiAutomator2 and Virtual Simulator testing.".into(),
            app_package: "com.tara.shopdemo".into(),
            app_activity: "com.tara.shopdemo.MainActivity".into(),
            platform: "Android".into(),
        })?;

        let demo_locators = vec![
            (
                "login.email_input",
                "Login",
                LocatorStrategy::Id,
                "com.tara.shopdemo:id/input_email",
                "Email input field on Login screen",
            ),
            (
                "login.password_input",
                "Login",
                LocatorStrategy::Id,
                "com.tara.shopdemo:id/input_password",
                "Password input field on Login screen",
            ),
            (
                "login.submit_button",
                "Login",
                LocatorStrategy::AccessibilityId,
                "Sign In Button",
                "Primary Sign In CTA",
            ),
            (
                "home.welcome_banner",
                "Home",
                LocatorStrategy::Id,
                "com.tara.shopdemo:id/tv_welcome",
                "Greeting header after authentication",
            ),
            (
                "home.search_bar",
                "Home",
                LocatorStrategy::AccessibilityId,
                "Search Products",
                "Global catalog search input",
            ),
            (
                "home.cart_badge",
                "Home",
                LocatorStrategy::Id,
                "com.tara.shopdemo:id/badge_cart",
                "Cart item counter badge",
            ),
            (
                "webview.checkout_title",
                "WebView Checkout",
                LocatorStrategy::CssSelector,
                "h1.checkout-title",
                "Hybrid WebView checkout heading",
            ),
        ];

        for (name, screen, strategy, selector, notes) in demo_locators {
            self.upsert_locator(
                None,
                UpsertLocatorRequest {
                    project_id: project.id.clone(),
                    name: name.into(),
                    screen: screen.into(),
                    strategy,
                    selector: selector.into(),
                    fallback_selectors: vec![],
                    notes: notes.into(),
                },
            )?;
        }

        let mut staging_vars = HashMap::new();
        staging_vars.insert("email".into(), "qa.tara@example.com".into());
        staging_vars.insert("password".into(), "TaraSecret123!".into());
        staging_vars.insert("expected_user".into(), "Welcome, Tara QA".into());
        staging_vars.insert("deep_link".into(), "tara://shop/promo".into());
        self.upsert_environment(
            None,
            UpsertEnvironmentRequest {
                project_id: project.id.clone(),
                name: "Staging".into(),
                variables: staging_vars,
            },
        )?;

        let mut prod_vars = HashMap::new();
        prod_vars.insert("email".into(), "smoke@example.com".into());
        prod_vars.insert("password".into(), "ProdSmoke#2026".into());
        prod_vars.insert("expected_user".into(), "Welcome, Smoke".into());
        prod_vars.insert("deep_link".into(), "tara://shop/home".into());
        self.upsert_environment(
            None,
            UpsertEnvironmentRequest {
                project_id: project.id.clone(),
                name: "Production".into(),
                variables: prod_vars,
            },
        )?;

        self.upsert_execution_profile(
            Some("profile-virtual-sim".into()),
            UpsertExecutionProfileRequest {
                name: "TARA Virtual Android Simulator".into(),
                provider: ProviderKind::VirtualSimulator,
                server_url: "virtual://android-14-pixel-8".into(),
                username: String::new(),
                access_key: String::new(),
                capabilities: json!({
                    "platformName": "Android",
                    "appium:automationName": "UiAutomator2",
                    "appium:deviceName": "Pixel 8 API 34 (Virtual)",
                    "appium:appPackage": "com.tara.shopdemo",
                    "appium:appActivity": "com.tara.shopdemo.MainActivity",
                    "appium:noReset": false
                }),
                record_video: false,
                screenshot_on_fail: true,
            },
        )?;

        self.upsert_execution_profile(
            Some("profile-local-appium".into()),
            UpsertExecutionProfileRequest {
                name: "Local Appium 2 (UiAutomator2)".into(),
                provider: ProviderKind::LocalAppium,
                server_url: "http://127.0.0.1:4723".into(),
                username: String::new(),
                access_key: String::new(),
                capabilities: json!({
                    "platformName": "Android",
                    "appium:automationName": "UiAutomator2",
                    "appium:newCommandTimeout": 120,
                    "appium:waitForIdleTimeout": 0,
                    "appium:autoGrantPermissions": true,
                    "appium:ensureWebviewsHavePages": true
                }),
                record_video: true,
                screenshot_on_fail: true,
            },
        )?;

        self.upsert_execution_profile(
            Some("profile-browserstack".into()),
            UpsertExecutionProfileRequest {
                name: "BrowserStack App Automate".into(),
                provider: ProviderKind::BrowserStack,
                server_url: "https://hub-cloud.browserstack.com/wd/hub".into(),
                username: "{{BS_USERNAME}}".into(),
                access_key: "{{BS_ACCESS_KEY}}".into(),
                capabilities: json!({
                    "platformName": "android",
                    "appium:platformVersion": "14.0",
                    "appium:deviceName": "Google Pixel 8",
                    "appium:app": "bs://your-app-hashed-id",
                    "bstack:options": {
                        "projectName": "TARA Mobile QA",
                        "buildName": "Android Release Pipeline",
                        "debug": true,
                        "networkLogs": true
                    }
                }),
                record_video: true,
                screenshot_on_fail: true,
            },
        )?;

        let smoke_suite = self.create_suite(CreateSuiteRequest {
            project_id: project.id.clone(),
            name: "Authentication & Checkout Smoke Suite".into(),
            description: "End-to-end Android Native + Hybrid WebView verification suite".into(),
            tags: vec!["smoke".into(), "critical".into(), "android".into()],
        })?;

        self.upsert_test_case(
            None,
            UpsertTestCaseRequest {
                suite_id: smoke_suite.id.clone(),
                name: "TC-01 Native Login & Catalog Search".into(),
                description: "Verifies user authentication with repository locators and searches catalog.".into(),
                priority: "critical".into(),
                tags: vec!["auth".into(), "native".into()],
                retry_count: 1,
                timeout_ms: 45_000,
                steps: vec![
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Launch ShopTara App".into(),
                        action: StepAction::LaunchApp { app_id: Some("com.tara.shopdemo".into()) },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: true,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Wait for email input".into(),
                        action: StepAction::WaitForVisible {
                            strategy: LocatorStrategy::RepoRef,
                            selector: "login.email_input".into(),
                            timeout_ms: 8000,
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Type user email".into(),
                        action: StepAction::TypeText {
                            strategy: LocatorStrategy::RepoRef,
                            selector: "login.email_input".into(),
                            text: "{{email}}".into(),
                            clear_first: true,
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Type user password".into(),
                        action: StepAction::TypeText {
                            strategy: LocatorStrategy::RepoRef,
                            selector: "login.password_input".into(),
                            text: "{{password}}".into(),
                            clear_first: true,
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Tap Sign In CTA".into(),
                        action: StepAction::Tap {
                            strategy: LocatorStrategy::RepoRef,
                            selector: "login.submit_button".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: true,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Verify welcome banner text".into(),
                        action: StepAction::AssertTextContains {
                            strategy: LocatorStrategy::RepoRef,
                            selector: "home.welcome_banner".into(),
                            expected: "Welcome".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: true,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Swipe feed down to load featured items".into(),
                        action: StepAction::Swipe {
                            direction: SwipeDirection::Up,
                            percent: 0.6,
                            duration_ms: 400,
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: true,
                        timeout_ms: None,
                    },
                ],
                dataset: vec![],
            },
        )?;

        let mut row1 = HashMap::new();
        row1.insert("search_query".into(), "Mechanical Keyboard".into());
        row1.insert("expected_cart".into(), "1".into());
        let mut row2 = HashMap::new();
        row2.insert("search_query".into(), "USB-C Dock".into());
        row2.insert("expected_cart".into(), "1".into());

        self.upsert_test_case(
            None,
            UpsertTestCaseRequest {
                suite_id: smoke_suite.id.clone(),
                name: "TC-02 Hybrid WebView Checkout (Data-Driven)".into(),
                description: "Switches from NATIVE_APP into WEBVIEW_com.tara.shopdemo and verifies checkout flow across dataset rows.".into(),
                priority: "high".into(),
                tags: vec!["hybrid".into(), "webview".into(), "data-driven".into()],
                retry_count: 0,
                timeout_ms: 45_000,
                steps: vec![
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Continue as Guest to enter catalog".into(),
                        action: StepAction::Tap {
                            strategy: LocatorStrategy::AccessibilityId,
                            selector: "Continue as Guest".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Type product search term".into(),
                        action: StepAction::TypeText {
                            strategy: LocatorStrategy::RepoRef,
                            selector: "home.search_bar".into(),
                            text: "{{search_query}}".into(),
                            clear_first: true,
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Tap Add to Cart button".into(),
                        action: StepAction::Tap {
                            strategy: LocatorStrategy::AccessibilityId,
                            selector: "Add To Cart".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: true,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Assert Cart Badge updated".into(),
                        action: StepAction::AssertTextEquals {
                            strategy: LocatorStrategy::RepoRef,
                            selector: "home.cart_badge".into(),
                            expected: "{{expected_cart}}".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Open Hybrid Checkout".into(),
                        action: StepAction::Tap {
                            strategy: LocatorStrategy::AccessibilityId,
                            selector: "Proceed to Checkout".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Switch to WebView context".into(),
                        action: StepAction::SwitchContext {
                            context_name: "WEBVIEW_com.tara.shopdemo".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Assert active context is WebView".into(),
                        action: StepAction::AssertContext {
                            expected_prefix: "WEBVIEW".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Assert WebView checkout heading".into(),
                        action: StepAction::AssertTextContains {
                            strategy: LocatorStrategy::RepoRef,
                            selector: "webview.checkout_title".into(),
                            expected: "Checkout".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: true,
                        timeout_ms: None,
                    },
                    TestStep {
                        id: Uuid::new_v4().to_string(),
                        name: "Switch back to Native context".into(),
                        action: StepAction::SwitchContext {
                            context_name: "NATIVE_APP".into(),
                        },
                        disabled: false,
                        continue_on_fail: false,
                        screenshot_after: false,
                        timeout_ms: None,
                    },
                ],
                dataset: vec![row1, row2],
            },
        )?;

        let _ = now;
        Ok(())
    }

    pub fn list_projects(&self) -> TaraResult<Vec<Project>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, description, app_package, app_activity, platform, created_at, updated_at FROM projects ORDER BY created_at DESC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(Project {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    description: r.get(2)?,
                    app_package: r.get(3)?,
                    app_activity: r.get(4)?,
                    platform: r.get(5)?,
                    created_at: r.get(6)?,
                    updated_at: r.get(7)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn get_project(&self, id: &str) -> TaraResult<Project> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, name, description, app_package, app_activity, platform, created_at, updated_at FROM projects WHERE id = ?1",
                params![id],
                |r| {
                    Ok(Project {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        description: r.get(2)?,
                        app_package: r.get(3)?,
                        app_activity: r.get(4)?,
                        platform: r.get(5)?,
                        created_at: r.get(6)?,
                        updated_at: r.get(7)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| TaraError::NotFound(format!("Project {id}")))
        })
    }

    pub fn create_project(&self, req: CreateProjectRequest) -> TaraResult<Project> {
        if req.name.trim().is_empty() {
            return Err(TaraError::Validation("Project name is required".into()));
        }
        let now = Utc::now().to_rfc3339();
        let project = Project {
            id: Uuid::new_v4().to_string(),
            name: req.name.trim().to_string(),
            description: req.description,
            app_package: req.app_package,
            app_activity: req.app_activity,
            platform: req.platform,
            created_at: now.clone(),
            updated_at: now,
        };
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO projects (id, name, description, app_package, app_activity, platform, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    project.id,
                    project.name,
                    project.description,
                    project.app_package,
                    project.app_activity,
                    project.platform,
                    project.created_at,
                    project.updated_at,
                ],
            )?;
            Ok(project)
        })
    }

    pub fn update_project(&self, id: &str, req: CreateProjectRequest) -> TaraResult<Project> {
        let mut existing = self.get_project(id)?;
        existing.name = req.name.trim().to_string();
        existing.description = req.description;
        existing.app_package = req.app_package;
        existing.app_activity = req.app_activity;
        existing.platform = req.platform;
        existing.updated_at = Utc::now().to_rfc3339();

        self.with_conn(|conn| {
            conn.execute(
                "UPDATE projects SET name=?1, description=?2, app_package=?3, app_activity=?4, platform=?5, updated_at=?6 WHERE id=?7",
                params![
                    existing.name,
                    existing.description,
                    existing.app_package,
                    existing.app_activity,
                    existing.platform,
                    existing.updated_at,
                    existing.id
                ],
            )?;
            Ok(existing)
        })
    }

    pub fn delete_project(&self, id: &str) -> TaraResult<()> {
        self.with_conn(|conn| {
            let affected = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
            if affected == 0 {
                return Err(TaraError::NotFound(format!("Project {id}")));
            }
            Ok(())
        })
    }

    pub fn list_suites(&self, project_id: Option<&str>) -> TaraResult<Vec<TestSuite>> {
        self.with_conn(|conn| {
            let sql = if project_id.is_some() {
                "SELECT id, project_id, name, description, tags_json, created_at, updated_at FROM test_suites WHERE project_id = ?1 ORDER BY created_at ASC"
            } else {
                "SELECT id, project_id, name, description, tags_json, created_at, updated_at FROM test_suites ORDER BY created_at ASC"
            };
            let mut stmt = conn.prepare(sql)?;
            let mapper = |r: &rusqlite::Row<'_>| -> rusqlite::Result<TestSuite> {
                let tags_raw: String = r.get(4)?;
                let tags: Vec<String> = serde_json::from_str(&tags_raw).unwrap_or_default();
                Ok(TestSuite {
                    id: r.get(0)?,
                    project_id: r.get(1)?,
                    name: r.get(2)?,
                    description: r.get(3)?,
                    tags,
                    created_at: r.get(5)?,
                    updated_at: r.get(6)?,
                })
            };
            let rows = if let Some(pid) = project_id {
                stmt.query_map(params![pid], mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                stmt.query_map([], mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            };
            Ok(rows)
        })
    }

    pub fn get_suite(&self, id: &str) -> TaraResult<TestSuite> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, project_id, name, description, tags_json, created_at, updated_at FROM test_suites WHERE id = ?1",
                params![id],
                |r| {
                    let tags_raw: String = r.get(4)?;
                    let tags: Vec<String> = serde_json::from_str(&tags_raw).unwrap_or_default();
                    Ok(TestSuite {
                        id: r.get(0)?,
                        project_id: r.get(1)?,
                        name: r.get(2)?,
                        description: r.get(3)?,
                        tags,
                        created_at: r.get(5)?,
                        updated_at: r.get(6)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| TaraError::NotFound(format!("Suite {id}")))
        })
    }

    pub fn create_suite(&self, req: CreateSuiteRequest) -> TaraResult<TestSuite> {
        if req.name.trim().is_empty() {
            return Err(TaraError::Validation("Suite name is required".into()));
        }
        let now = Utc::now().to_rfc3339();
        let suite = TestSuite {
            id: Uuid::new_v4().to_string(),
            project_id: req.project_id,
            name: req.name.trim().to_string(),
            description: req.description,
            tags: req.tags,
            created_at: now.clone(),
            updated_at: now,
        };
        let tags_json = serde_json::to_string(&suite.tags)?;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO test_suites (id, project_id, name, description, tags_json, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    suite.id,
                    suite.project_id,
                    suite.name,
                    suite.description,
                    tags_json,
                    suite.created_at,
                    suite.updated_at,
                ],
            )?;
            Ok(suite)
        })
    }

    pub fn delete_suite(&self, id: &str) -> TaraResult<()> {
        self.with_conn(|conn| {
            let affected = conn.execute("DELETE FROM test_suites WHERE id = ?1", params![id])?;
            if affected == 0 {
                return Err(TaraError::NotFound(format!("Suite {id}")));
            }
            Ok(())
        })
    }

    pub fn list_test_cases(&self, suite_id: Option<&str>) -> TaraResult<Vec<TestCase>> {
        self.with_conn(|conn| {
            let sql = if suite_id.is_some() {
                "SELECT id, suite_id, name, description, priority, tags_json, retry_count, timeout_ms, steps_json, dataset_json, created_at, updated_at FROM test_cases WHERE suite_id = ?1 ORDER BY created_at ASC"
            } else {
                "SELECT id, suite_id, name, description, priority, tags_json, retry_count, timeout_ms, steps_json, dataset_json, created_at, updated_at FROM test_cases ORDER BY created_at ASC"
            };
            let mut stmt = conn.prepare(sql)?;
            let mapper = |r: &rusqlite::Row<'_>| -> rusqlite::Result<TestCase> {
                let tags_raw: String = r.get(5)?;
                let steps_raw: String = r.get(8)?;
                let dataset_raw: String = r.get(9)?;
                Ok(TestCase {
                    id: r.get(0)?,
                    suite_id: r.get(1)?,
                    name: r.get(2)?,
                    description: r.get(3)?,
                    priority: r.get(4)?,
                    tags: serde_json::from_str(&tags_raw).unwrap_or_default(),
                    retry_count: r.get::<_, i64>(6)? as u32,
                    timeout_ms: r.get::<_, i64>(7)? as u64,
                    steps: serde_json::from_str(&steps_raw).unwrap_or_default(),
                    dataset: serde_json::from_str(&dataset_raw).unwrap_or_default(),
                    created_at: r.get(10)?,
                    updated_at: r.get(11)?,
                })
            };
            let rows = if let Some(sid) = suite_id {
                stmt.query_map(params![sid], mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                stmt.query_map([], mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            };
            Ok(rows)
        })
    }

    pub fn get_test_case(&self, id: &str) -> TaraResult<TestCase> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, suite_id, name, description, priority, tags_json, retry_count, timeout_ms, steps_json, dataset_json, created_at, updated_at FROM test_cases WHERE id = ?1",
                params![id],
                |r| {
                    let tags_raw: String = r.get(5)?;
                    let steps_raw: String = r.get(8)?;
                    let dataset_raw: String = r.get(9)?;
                    Ok(TestCase {
                        id: r.get(0)?,
                        suite_id: r.get(1)?,
                        name: r.get(2)?,
                        description: r.get(3)?,
                        priority: r.get(4)?,
                        tags: serde_json::from_str(&tags_raw).unwrap_or_default(),
                        retry_count: r.get::<_, i64>(6)? as u32,
                        timeout_ms: r.get::<_, i64>(7)? as u64,
                        steps: serde_json::from_str(&steps_raw).unwrap_or_default(),
                        dataset: serde_json::from_str(&dataset_raw).unwrap_or_default(),
                        created_at: r.get(10)?,
                        updated_at: r.get(11)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| TaraError::NotFound(format!("TestCase {id}")))
        })
    }

    pub fn upsert_test_case(
        &self,
        existing_id: Option<String>,
        req: UpsertTestCaseRequest,
    ) -> TaraResult<TestCase> {
        if req.name.trim().is_empty() {
            return Err(TaraError::Validation("Test case name is required".into()));
        }
        let now = Utc::now().to_rfc3339();
        let tags_json = serde_json::to_string(&req.tags)?;
        let steps_json = serde_json::to_string(&req.steps)?;
        let dataset_json = serde_json::to_string(&req.dataset)?;

        if let Some(id) = existing_id {
            let current = self.get_test_case(&id)?;
            let updated = TestCase {
                id: current.id.clone(),
                suite_id: req.suite_id,
                name: req.name.trim().to_string(),
                description: req.description,
                priority: req.priority,
                tags: req.tags,
                retry_count: req.retry_count,
                timeout_ms: req.timeout_ms,
                steps: req.steps,
                dataset: req.dataset,
                created_at: current.created_at,
                updated_at: now,
            };
            self.with_conn(|conn| {
                conn.execute(
                    "UPDATE test_cases SET suite_id=?1, name=?2, description=?3, priority=?4, tags_json=?5, retry_count=?6, timeout_ms=?7, steps_json=?8, dataset_json=?9, updated_at=?10 WHERE id=?11",
                    params![
                        updated.suite_id,
                        updated.name,
                        updated.description,
                        updated.priority,
                        tags_json,
                        updated.retry_count as i64,
                        updated.timeout_ms as i64,
                        steps_json,
                        dataset_json,
                        updated.updated_at,
                        updated.id,
                    ],
                )?;
                Ok(updated)
            })
        } else {
            let tc = TestCase {
                id: Uuid::new_v4().to_string(),
                suite_id: req.suite_id,
                name: req.name.trim().to_string(),
                description: req.description,
                priority: req.priority,
                tags: req.tags,
                retry_count: req.retry_count,
                timeout_ms: req.timeout_ms,
                steps: req.steps,
                dataset: req.dataset,
                created_at: now.clone(),
                updated_at: now,
            };
            self.with_conn(|conn| {
                conn.execute(
                    "INSERT INTO test_cases (id, suite_id, name, description, priority, tags_json, retry_count, timeout_ms, steps_json, dataset_json, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                    params![
                        tc.id,
                        tc.suite_id,
                        tc.name,
                        tc.description,
                        tc.priority,
                        tags_json,
                        tc.retry_count as i64,
                        tc.timeout_ms as i64,
                        steps_json,
                        dataset_json,
                        tc.created_at,
                        tc.updated_at,
                    ],
                )?;
                Ok(tc)
            })
        }
    }

    pub fn delete_test_case(&self, id: &str) -> TaraResult<()> {
        self.with_conn(|conn| {
            let affected = conn.execute("DELETE FROM test_cases WHERE id = ?1", params![id])?;
            if affected == 0 {
                return Err(TaraError::NotFound(format!("TestCase {id}")));
            }
            Ok(())
        })
    }

    pub fn list_locators(&self, project_id: Option<&str>) -> TaraResult<Vec<LocatorEntry>> {
        self.with_conn(|conn| {
            let sql = if project_id.is_some() {
                "SELECT id, project_id, name, screen, strategy, selector, fallbacks_json, notes, updated_at FROM locators WHERE project_id = ?1 ORDER BY screen ASC, name ASC"
            } else {
                "SELECT id, project_id, name, screen, strategy, selector, fallbacks_json, notes, updated_at FROM locators ORDER BY screen ASC, name ASC"
            };
            let mut stmt = conn.prepare(sql)?;
            let mapper = |r: &rusqlite::Row<'_>| -> rusqlite::Result<LocatorEntry> {
                let strat_str: String = r.get(4)?;
                let strategy: LocatorStrategy =
                    serde_json::from_str(&format!("\"{strat_str}\"")).unwrap_or(LocatorStrategy::Id);
                let fallbacks_raw: String = r.get(6)?;
                let fallback_selectors: Vec<LocatorCandidate> =
                    serde_json::from_str(&fallbacks_raw).unwrap_or_default();
                Ok(LocatorEntry {
                    id: r.get(0)?,
                    project_id: r.get(1)?,
                    name: r.get(2)?,
                    screen: r.get(3)?,
                    strategy,
                    selector: r.get(5)?,
                    fallback_selectors,
                    notes: r.get(7)?,
                    updated_at: r.get(8)?,
                })
            };
            let rows = if let Some(pid) = project_id {
                stmt.query_map(params![pid], mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                stmt.query_map([], mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            };
            Ok(rows)
        })
    }

    pub fn upsert_locator(
        &self,
        existing_id: Option<String>,
        req: UpsertLocatorRequest,
    ) -> TaraResult<LocatorEntry> {
        let now = Utc::now().to_rfc3339();
        let id = existing_id.unwrap_or_else(|| Uuid::new_v4().to_string());
        let strategy_raw = serde_json::to_string(&req.strategy)?
            .trim_matches('"')
            .to_string();
        let fallbacks_json = serde_json::to_string(&req.fallback_selectors)?;
        let entry = LocatorEntry {
            id: id.clone(),
            project_id: req.project_id,
            name: req.name,
            screen: req.screen,
            strategy: req.strategy,
            selector: req.selector,
            fallback_selectors: req.fallback_selectors,
            notes: req.notes,
            updated_at: now,
        };
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO locators (id, project_id, name, screen, strategy, selector, fallbacks_json, notes, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(id) DO UPDATE SET
                   project_id=excluded.project_id,
                   name=excluded.name,
                   screen=excluded.screen,
                   strategy=excluded.strategy,
                   selector=excluded.selector,
                   fallbacks_json=excluded.fallbacks_json,
                   notes=excluded.notes,
                   updated_at=excluded.updated_at",
                params![
                    entry.id,
                    entry.project_id,
                    entry.name,
                    entry.screen,
                    strategy_raw,
                    entry.selector,
                    fallbacks_json,
                    entry.notes,
                    entry.updated_at,
                ],
            )?;
            Ok(entry)
        })
    }

    pub fn delete_locator(&self, id: &str) -> TaraResult<()> {
        self.with_conn(|conn| {
            let affected = conn.execute("DELETE FROM locators WHERE id = ?1", params![id])?;
            if affected == 0 {
                return Err(TaraError::NotFound(format!("Locator {id}")));
            }
            Ok(())
        })
    }

    pub fn list_environments(&self, project_id: Option<&str>) -> TaraResult<Vec<EnvironmentProfile>> {
        self.with_conn(|conn| {
            let sql = if project_id.is_some() {
                "SELECT id, project_id, name, variables_json, updated_at FROM env_profiles WHERE project_id = ?1 ORDER BY name ASC"
            } else {
                "SELECT id, project_id, name, variables_json, updated_at FROM env_profiles ORDER BY name ASC"
            };
            let mut stmt = conn.prepare(sql)?;
            let mapper = |r: &rusqlite::Row<'_>| -> rusqlite::Result<EnvironmentProfile> {
                let vars_raw: String = r.get(3)?;
                Ok(EnvironmentProfile {
                    id: r.get(0)?,
                    project_id: r.get(1)?,
                    name: r.get(2)?,
                    variables: serde_json::from_str(&vars_raw).unwrap_or_default(),
                    updated_at: r.get(4)?,
                })
            };
            let rows = if let Some(pid) = project_id {
                stmt.query_map(params![pid], mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            } else {
                stmt.query_map([], mapper)?
                    .collect::<Result<Vec<_>, _>>()?
            };
            Ok(rows)
        })
    }

    pub fn get_environment(&self, id: &str) -> TaraResult<EnvironmentProfile> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, project_id, name, variables_json, updated_at FROM env_profiles WHERE id = ?1",
                params![id],
                |r| {
                    let vars_raw: String = r.get(3)?;
                    Ok(EnvironmentProfile {
                        id: r.get(0)?,
                        project_id: r.get(1)?,
                        name: r.get(2)?,
                        variables: serde_json::from_str(&vars_raw).unwrap_or_default(),
                        updated_at: r.get(4)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| TaraError::NotFound(format!("Environment {id}")))
        })
    }

    pub fn upsert_environment(
        &self,
        existing_id: Option<String>,
        req: UpsertEnvironmentRequest,
    ) -> TaraResult<EnvironmentProfile> {
        let now = Utc::now().to_rfc3339();
        let id = existing_id.unwrap_or_else(|| Uuid::new_v4().to_string());
        let vars_json = serde_json::to_string(&req.variables)?;
        let env = EnvironmentProfile {
            id,
            project_id: req.project_id,
            name: req.name,
            variables: req.variables,
            updated_at: now,
        };
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO env_profiles (id, project_id, name, variables_json, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(id) DO UPDATE SET
                   project_id=excluded.project_id,
                   name=excluded.name,
                   variables_json=excluded.variables_json,
                   updated_at=excluded.updated_at",
                params![env.id, env.project_id, env.name, vars_json, env.updated_at],
            )?;
            Ok(env)
        })
    }

    pub fn delete_environment(&self, id: &str) -> TaraResult<()> {
        self.with_conn(|conn| {
            let affected = conn.execute("DELETE FROM env_profiles WHERE id = ?1", params![id])?;
            if affected == 0 {
                return Err(TaraError::NotFound(format!("Environment {id}")));
            }
            Ok(())
        })
    }

    pub fn list_execution_profiles(&self) -> TaraResult<Vec<ExecutionProfile>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, name, provider, server_url, username, access_key, capabilities_json, record_video, screenshot_on_fail, updated_at FROM execution_profiles ORDER BY name ASC",
            )?;
            let rows = stmt.query_map([], |r| {
                let provider_raw: String = r.get(2)?;
                let provider: ProviderKind = serde_json::from_str(&format!("\"{provider_raw}\""))
                    .unwrap_or(ProviderKind::LocalAppium);
                let caps_raw: String = r.get(6)?;
                let capabilities: Value = serde_json::from_str(&caps_raw).unwrap_or(json!({}));
                Ok(ExecutionProfile {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    provider,
                    server_url: r.get(3)?,
                    username: r.get(4)?,
                    access_key: r.get(5)?,
                    capabilities,
                    record_video: r.get::<_, i64>(7)? != 0,
                    screenshot_on_fail: r.get::<_, i64>(8)? != 0,
                    updated_at: r.get(9)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn get_execution_profile(&self, id: &str) -> TaraResult<ExecutionProfile> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, name, provider, server_url, username, access_key, capabilities_json, record_video, screenshot_on_fail, updated_at FROM execution_profiles WHERE id = ?1",
                params![id],
                |r| {
                    let provider_raw: String = r.get(2)?;
                    let provider: ProviderKind =
                        serde_json::from_str(&format!("\"{provider_raw}\""))
                            .unwrap_or(ProviderKind::LocalAppium);
                    let caps_raw: String = r.get(6)?;
                    let capabilities: Value = serde_json::from_str(&caps_raw).unwrap_or(json!({}));
                    Ok(ExecutionProfile {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        provider,
                        server_url: r.get(3)?,
                        username: r.get(4)?,
                        access_key: r.get(5)?,
                        capabilities,
                        record_video: r.get::<_, i64>(7)? != 0,
                        screenshot_on_fail: r.get::<_, i64>(8)? != 0,
                        updated_at: r.get(9)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| TaraError::NotFound(format!("ExecutionProfile {id}")))
        })
    }

    pub fn upsert_execution_profile(
        &self,
        existing_id: Option<String>,
        req: UpsertExecutionProfileRequest,
    ) -> TaraResult<ExecutionProfile> {
        let now = Utc::now().to_rfc3339();
        let id = existing_id.unwrap_or_else(|| Uuid::new_v4().to_string());
        let provider_raw = serde_json::to_string(&req.provider)?
            .trim_matches('"')
            .to_string();
        let caps_json = serde_json::to_string(&req.capabilities)?;
        let profile = ExecutionProfile {
            id,
            name: req.name,
            provider: req.provider,
            server_url: req.server_url,
            username: req.username,
            access_key: req.access_key,
            capabilities: req.capabilities,
            record_video: req.record_video,
            screenshot_on_fail: req.screenshot_on_fail,
            updated_at: now,
        };
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO execution_profiles (id, name, provider, server_url, username, access_key, capabilities_json, record_video, screenshot_on_fail, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(id) DO UPDATE SET
                   name=excluded.name,
                   provider=excluded.provider,
                   server_url=excluded.server_url,
                   username=excluded.username,
                   access_key=excluded.access_key,
                   capabilities_json=excluded.capabilities_json,
                   record_video=excluded.record_video,
                   screenshot_on_fail=excluded.screenshot_on_fail,
                   updated_at=excluded.updated_at",
                params![
                    profile.id,
                    profile.name,
                    provider_raw,
                    profile.server_url,
                    profile.username,
                    profile.access_key,
                    caps_json,
                    if profile.record_video { 1 } else { 0 },
                    if profile.screenshot_on_fail { 1 } else { 0 },
                    profile.updated_at,
                ],
            )?;
            Ok(profile)
        })
    }

    pub fn delete_execution_profile(&self, id: &str) -> TaraResult<()> {
        self.with_conn(|conn| {
            let affected =
                conn.execute("DELETE FROM execution_profiles WHERE id = ?1", params![id])?;
            if affected == 0 {
                return Err(TaraError::NotFound(format!("ExecutionProfile {id}")));
            }
            Ok(())
        })
    }

    pub fn list_apks(&self) -> TaraResult<Vec<ApkArtifact>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, filename, file_path, file_size_bytes, package_name, version_name, uploaded_at FROM apk_artifacts ORDER BY uploaded_at DESC",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(ApkArtifact {
                    id: r.get(0)?,
                    filename: r.get(1)?,
                    file_path: r.get(2)?,
                    file_size_bytes: r.get::<_, i64>(3)? as u64,
                    package_name: r.get(4)?,
                    version_name: r.get(5)?,
                    uploaded_at: r.get(6)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn get_apk(&self, id: &str) -> TaraResult<ApkArtifact> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, filename, file_path, file_size_bytes, package_name, version_name, uploaded_at FROM apk_artifacts WHERE id = ?1",
                params![id],
                |r| {
                    Ok(ApkArtifact {
                        id: r.get(0)?,
                        filename: r.get(1)?,
                        file_path: r.get(2)?,
                        file_size_bytes: r.get::<_, i64>(3)? as u64,
                        package_name: r.get(4)?,
                        version_name: r.get(5)?,
                        uploaded_at: r.get(6)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| TaraError::NotFound(format!("ApkArtifact {id}")))
        })
    }

    pub fn insert_apk(&self, apk: ApkArtifact) -> TaraResult<ApkArtifact> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO apk_artifacts (id, filename, file_path, file_size_bytes, package_name, version_name, uploaded_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    apk.id,
                    apk.filename,
                    apk.file_path,
                    apk.file_size_bytes as i64,
                    apk.package_name,
                    apk.version_name,
                    apk.uploaded_at,
                ],
            )?;
            Ok(apk)
        })
    }

    pub fn delete_apk(&self, id: &str) -> TaraResult<()> {
        self.with_conn(|conn| {
            let affected = conn.execute("DELETE FROM apk_artifacts WHERE id = ?1", params![id])?;
            if affected == 0 {
                return Err(TaraError::NotFound(format!("ApkArtifact {id}")));
            }
            Ok(())
        })
    }

    pub fn insert_run(&self, run: &TestRun) -> TaraResult<()> {
        let status_raw = serde_json::to_string(&run.status)?
            .trim_matches('"')
            .to_string();
        let devices_json = serde_json::to_string(&run.device_udids)?;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO test_runs (id, project_id, suite_id, execution_profile_id, environment_id, trigger, status, parallel_workers, total_cases, passed_cases, failed_cases, duration_ms, device_udids_json, started_at, finished_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                params![
                    run.id,
                    run.project_id,
                    run.suite_id,
                    run.execution_profile_id,
                    run.environment_id,
                    run.trigger,
                    status_raw,
                    run.parallel_workers as i64,
                    run.total_cases as i64,
                    run.passed_cases as i64,
                    run.failed_cases as i64,
                    run.duration_ms as i64,
                    devices_json,
                    run.started_at,
                    run.finished_at,
                ],
            )?;
            Ok(())
        })
    }

    pub fn update_run(&self, run: &TestRun) -> TaraResult<()> {
        let status_raw = serde_json::to_string(&run.status)?
            .trim_matches('"')
            .to_string();
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE test_runs SET status=?1, total_cases=?2, passed_cases=?3, failed_cases=?4, duration_ms=?5, finished_at=?6 WHERE id=?7",
                params![
                    status_raw,
                    run.total_cases as i64,
                    run.passed_cases as i64,
                    run.failed_cases as i64,
                    run.duration_ms as i64,
                    run.finished_at,
                    run.id,
                ],
            )?;
            Ok(())
        })
    }

    pub fn upsert_run_item(&self, item: &TestRunItem) -> TaraResult<()> {
        let status_raw = serde_json::to_string(&item.status)?
            .trim_matches('"')
            .to_string();
        let steps_json = serde_json::to_string(&item.step_results)?;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO test_run_items (id, run_id, test_case_id, test_case_name, device_udid, data_row_index, attempt, status, duration_ms, error_message, video_path, step_results_json, started_at, finished_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
                 ON CONFLICT(id) DO UPDATE SET
                   attempt=excluded.attempt,
                   status=excluded.status,
                   duration_ms=excluded.duration_ms,
                   error_message=excluded.error_message,
                   video_path=excluded.video_path,
                   step_results_json=excluded.step_results_json,
                   finished_at=excluded.finished_at",
                params![
                    item.id,
                    item.run_id,
                    item.test_case_id,
                    item.test_case_name,
                    item.device_udid,
                    item.data_row_index.map(|i| i as i64),
                    item.attempt as i64,
                    status_raw,
                    item.duration_ms as i64,
                    item.error_message,
                    item.video_path,
                    steps_json,
                    item.started_at,
                    item.finished_at,
                ],
            )?;
            Ok(())
        })
    }

    pub fn list_runs(&self, limit: usize) -> TaraResult<Vec<TestRun>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, project_id, suite_id, execution_profile_id, environment_id, trigger, status, parallel_workers, total_cases, passed_cases, failed_cases, duration_ms, device_udids_json, started_at, finished_at FROM test_runs ORDER BY started_at DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit as i64], |r| {
                let status_raw: String = r.get(6)?;
                let status: RunStatus =
                    serde_json::from_str(&format!("\"{status_raw}\"")).unwrap_or(RunStatus::Queued);
                let devices_raw: String = r.get(12)?;
                let device_udids: Vec<String> = serde_json::from_str(&devices_raw).unwrap_or_default();
                Ok(TestRun {
                    id: r.get(0)?,
                    project_id: r.get(1)?,
                    suite_id: r.get(2)?,
                    execution_profile_id: r.get(3)?,
                    environment_id: r.get(4)?,
                    trigger: r.get(5)?,
                    status,
                    parallel_workers: r.get::<_, i64>(7)? as usize,
                    total_cases: r.get::<_, i64>(8)? as usize,
                    passed_cases: r.get::<_, i64>(9)? as usize,
                    failed_cases: r.get::<_, i64>(10)? as usize,
                    duration_ms: r.get::<_, i64>(11)? as u64,
                    device_udids,
                    started_at: r.get(13)?,
                    finished_at: r.get(14)?,
                    items: vec![],
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
    }

    pub fn get_run(&self, id: &str) -> TaraResult<TestRun> {
        let mut run = self.with_conn(|conn| {
            conn.query_row(
                "SELECT id, project_id, suite_id, execution_profile_id, environment_id, trigger, status, parallel_workers, total_cases, passed_cases, failed_cases, duration_ms, device_udids_json, started_at, finished_at FROM test_runs WHERE id = ?1",
                params![id],
                |r| {
                    let status_raw: String = r.get(6)?;
                    let status: RunStatus = serde_json::from_str(&format!("\"{status_raw}\""))
                        .unwrap_or(RunStatus::Queued);
                    let devices_raw: String = r.get(12)?;
                    let device_udids: Vec<String> =
                        serde_json::from_str(&devices_raw).unwrap_or_default();
                    Ok(TestRun {
                        id: r.get(0)?,
                        project_id: r.get(1)?,
                        suite_id: r.get(2)?,
                        execution_profile_id: r.get(3)?,
                        environment_id: r.get(4)?,
                        trigger: r.get(5)?,
                        status,
                        parallel_workers: r.get::<_, i64>(7)? as usize,
                        total_cases: r.get::<_, i64>(8)? as usize,
                        passed_cases: r.get::<_, i64>(9)? as usize,
                        failed_cases: r.get::<_, i64>(10)? as usize,
                        duration_ms: r.get::<_, i64>(11)? as u64,
                        device_udids,
                        started_at: r.get(13)?,
                        finished_at: r.get(14)?,
                        items: vec![],
                    })
                },
            )
            .optional()?
            .ok_or_else(|| TaraError::NotFound(format!("TestRun {id}")))
        })?;

        run.items = self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, run_id, test_case_id, test_case_name, device_udid, data_row_index, attempt, status, duration_ms, error_message, video_path, step_results_json, started_at, finished_at FROM test_run_items WHERE run_id = ?1 ORDER BY started_at ASC",
            )?;
            let rows = stmt.query_map(params![id], |r| {
                let status_raw: String = r.get(7)?;
                let status: RunStatus = serde_json::from_str(&format!("\"{status_raw}\""))
                    .unwrap_or(RunStatus::Queued);
                let steps_raw: String = r.get(11)?;
                let step_results: Vec<StepResult> =
                    serde_json::from_str(&steps_raw).unwrap_or_default();
                Ok(TestRunItem {
                    id: r.get(0)?,
                    run_id: r.get(1)?,
                    test_case_id: r.get(2)?,
                    test_case_name: r.get(3)?,
                    device_udid: r.get(4)?,
                    data_row_index: r.get::<_, Option<i64>>(5)?.map(|v| v as usize),
                    attempt: r.get::<_, i64>(6)? as u32,
                    status,
                    duration_ms: r.get::<_, i64>(8)? as u64,
                    error_message: r.get(9)?,
                    video_path: r.get(10)?,
                    step_results,
                    started_at: r.get(12)?,
                    finished_at: r.get(13)?,
                })
            })?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })?;

        Ok(run)
    }

    pub fn get_setting(&self, key: &str) -> TaraResult<Option<String>> {
        self.with_conn(|conn| {
            Ok(conn
                .query_row(
                    "SELECT value FROM app_settings WHERE key = ?1",
                    params![key],
                    |r| r.get(0),
                )
                .optional()?)
        })
    }

    pub fn set_setting(&self, key: &str, value: &str) -> TaraResult<()> {
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO app_settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn database_migrates_seeds_and_performs_crud() {
        let tmp = NamedTempFile::new().unwrap();
        let db = Database::open(tmp.path()).unwrap();

        let projects = db.list_projects().unwrap();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].name, "ShopTara Mobile App");

        let suites = db.list_suites(Some(&projects[0].id)).unwrap();
        assert_eq!(suites.len(), 1);

        let cases = db.list_test_cases(Some(&suites[0].id)).unwrap();
        assert_eq!(cases.len(), 2);
        assert_eq!(cases[1].dataset.len(), 2);

        let profiles = db.list_execution_profiles().unwrap();
        assert!(profiles.len() >= 3);

        let custom = db
            .create_project(CreateProjectRequest {
                name: "Banking QA".into(),
                description: "Fintech".into(),
                app_package: "com.bank.app".into(),
                app_activity: ".MainActivity".into(),
                platform: "Android".into(),
            })
            .unwrap();
        assert_eq!(db.list_projects().unwrap().len(), 2);
        db.delete_project(&custom.id).unwrap();
        assert_eq!(db.list_projects().unwrap().len(), 1);
    }
}
