use crate::appium::DriverSession;
use crate::appium::capabilities::{build_server_url, build_w3c_capabilities};
use crate::appium::client::AppiumHttpSession;
use crate::appium::simulator::VirtualSimulatorSession;
use crate::config::AppConfig;
use crate::db::Database;
use crate::engine::{StartRunRequest, TestEngine};
use crate::error::{TaraError, TaraResult};
use crate::inspector::{InspectorSnapshot, MatchedNodeSummary, match_nodes, parse_ui_source};
use crate::managers::adb::AdbManager;
use crate::managers::appium_server::AppiumServerManager;
use crate::managers::doctor::run_doctor;
use crate::models::{
    ApkArtifact, AppiumServerConfig, AppiumServerStatus, CreateProjectRequest, CreateSuiteRequest,
    DeviceInfo, DoctorReport, EnvironmentProfile, ExecutionProfile, LiveEvent, LocatorEntry,
    LocatorStrategy, Project, ProviderKind, RunStatus, SwipeDirection, TestCase, TestRun,
    TestSuite, UpsertEnvironmentRequest, UpsertExecutionProfileRequest, UpsertLocatorRequest,
    UpsertTestCaseRequest,
};
use crate::reports::{
    export_allure_json, export_html_report, export_junit_xml, export_suite_yaml, generate_cicd_template,
    generate_code, import_suite_yaml,
};
use axum::extract::ws::{Message, WebSocket};
use axum::extract::{Multipart, Path, Query, State, WebSocketUpgrade};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{delete, get, post, put};
use axum::{Json, Router};
use base64::Engine;
use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{Mutex, broadcast};
use tower_http::cors::CorsLayer;
use tower_http::services::{ServeDir, ServeFile};
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db: Database,
    pub adb: AdbManager,
    pub appium_servers: AppiumServerManager,
    pub engine: TestEngine,
    pub tx: broadcast::Sender<LiveEvent>,
    pub inspector_sessions: Arc<Mutex<HashMap<String, Arc<Box<dyn DriverSession>>>>>,
}

pub fn build_router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", get(health))
        .route("/doctor", get(doctor))
        .route("/analytics", get(analytics))
        .route("/settings", get(get_settings).post(save_settings))
        .route("/projects", get(list_projects).post(create_project))
        .route(
            "/projects/{id}",
            get(get_project).put(update_project).delete(delete_project),
        )
        .route("/projects/{id}/import/yaml", post(import_yaml))
        .route("/suites", get(list_suites).post(create_suite))
        .route("/suites/{id}", delete(delete_suite))
        .route("/suites/{id}/export/yaml", get(export_yaml))
        .route("/test-cases", get(list_test_cases).post(create_test_case))
        .route(
            "/test-cases/{id}",
            get(get_test_case)
                .put(update_test_case)
                .delete(delete_test_case),
        )
        .route("/test-cases/{id}/codegen", get(codegen_test_case))
        .route("/locators", get(list_locators).post(create_locator))
        .route(
            "/locators/{id}",
            put(update_locator).delete(delete_locator),
        )
        .route("/environments", get(list_environments).post(create_environment))
        .route(
            "/environments/{id}",
            put(update_environment).delete(delete_environment),
        )
        .route(
            "/execution-profiles",
            get(list_execution_profiles).post(create_execution_profile),
        )
        .route(
            "/execution-profiles/{id}",
            put(update_execution_profile).delete(delete_execution_profile),
        )
        .route("/devices", get(list_devices))
        .route("/devices/connect", post(connect_adb_device))
        .route("/devices/{udid}/disconnect", post(disconnect_adb_device))
        .route("/devices/{udid}/install-apk", post(install_apk_on_device))
        .route("/devices/{udid}/uninstall", post(uninstall_on_device))
        .route("/devices/{udid}/logcat", get(get_logcat))
        .route("/devices/{udid}/logcat/start", post(start_logcat))
        .route("/devices/{udid}/logcat/stop", post(stop_logcat))
        .route("/apks", get(list_apks).post(upload_apk))
        .route("/apks/{id}", delete(delete_apk))
        .route(
            "/appium-servers",
            get(list_appium_servers).post(upsert_appium_server),
        )
        .route("/appium-servers/{id}", delete(delete_appium_server))
        .route("/appium-servers/{id}/start", post(start_appium_server))
        .route("/appium-servers/{id}/stop", post(stop_appium_server))
        .route("/appium-servers/{id}/probe", get(probe_appium_server))
        .route("/inspector/session", post(start_inspector_session))
        .route(
            "/inspector/session/{id}",
            delete(close_inspector_session),
        )
        .route(
            "/inspector/session/{id}/snapshot",
            get(inspector_snapshot),
        )
        .route(
            "/inspector/session/{id}/action",
            post(inspector_action),
        )
        .route(
            "/inspector/session/{id}/test-locator",
            post(inspector_test_locator),
        )
        .route("/runs", get(list_runs).post(start_run))
        .route("/runs/{id}", get(get_run))
        .route("/runs/{id}/abort", post(abort_run))
        .route("/runs/{id}/export/html", get(export_run_html))
        .route("/runs/{id}/export/junit", get(export_run_junit))
        .route("/runs/{id}/export/allure", get(export_run_allure))
        .route("/cicd/template", get(cicd_template));

    let artifacts_service = ServeDir::new(&state.config.artifacts_dir);
    let index_html = state.config.frontend_dir.join("index.html");
    let frontend_service = ServeDir::new(&state.config.frontend_dir).fallback(ServeFile::new(index_html));

    Router::new()
        .nest("/api", api)
        .route("/ws/events", get(ws_handler))
        .nest_service("/artifacts", artifacts_service)
        .fallback_service(frontend_service)
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "TARA",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

async fn doctor(State(state): State<AppState>) -> Json<DoctorReport> {
    let custom_adb = state.db.get_setting("adb_path").ok().flatten();
    let custom_sdk = state.db.get_setting("android_home").ok().flatten();
    Json(run_doctor(custom_adb.as_deref(), custom_sdk.as_deref()).await)
}

#[derive(Serialize)]
struct AnalyticsSummary {
    total_projects: usize,
    total_suites: usize,
    total_cases: usize,
    total_locators: usize,
    total_runs: usize,
    pass_rate_percent: f64,
    avg_duration_ms: u64,
    recent_runs: Vec<TestRun>,
    flaky_cases: Vec<FlakyCaseSummary>,
}

#[derive(Serialize)]
struct FlakyCaseSummary {
    test_case_name: String,
    failures: usize,
    total_executions: usize,
}

async fn analytics(State(state): State<AppState>) -> TaraResult<Json<AnalyticsSummary>> {
    let projects = state.db.list_projects()?;
    let suites = state.db.list_suites(None)?;
    let cases = state.db.list_test_cases(None)?;
    let locators = state.db.list_locators(None)?;
    let runs = state.db.list_runs(30)?;

    let mut total_case_execs = 0usize;
    let mut passed_case_execs = 0usize;
    let mut total_dur = 0u64;
    let mut failure_map: HashMap<String, (usize, usize)> = HashMap::new();

    for r in &runs {
        total_case_execs += r.total_cases;
        passed_case_execs += r.passed_cases;
        total_dur += r.duration_ms;
        if let Ok(full) = state.db.get_run(&r.id) {
            for item in full.items {
                let entry = failure_map.entry(item.test_case_name).or_insert((0, 0));
                entry.1 += 1;
                if item.status != RunStatus::Passed {
                    entry.0 += 1;
                }
            }
        }
    }

    let pass_rate_percent = if total_case_execs > 0 {
        (passed_case_execs as f64 / total_case_execs as f64) * 100.0
    } else {
        0.0
    };
    let avg_duration_ms = if !runs.is_empty() {
        total_dur / runs.len() as u64
    } else {
        0
    };

    let mut flaky_cases: Vec<FlakyCaseSummary> = failure_map
        .into_iter()
        .filter(|(_, (f, _))| *f > 0)
        .map(|(name, (failures, total_executions))| FlakyCaseSummary {
            test_case_name: name,
            failures,
            total_executions,
        })
        .collect();
    flaky_cases.sort_by(|a, b| b.failures.cmp(&a.failures));
    flaky_cases.truncate(5);

    Ok(Json(AnalyticsSummary {
        total_projects: projects.len(),
        total_suites: suites.len(),
        total_cases: cases.len(),
        total_locators: locators.len(),
        total_runs: runs.len(),
        pass_rate_percent,
        avg_duration_ms,
        recent_runs: runs.into_iter().take(10).collect(),
        flaky_cases,
    }))
}

#[derive(Serialize, Deserialize)]
struct SettingsPayload {
    #[serde(default)]
    adb_path: String,
    #[serde(default)]
    android_home: String,
    #[serde(default)]
    appium_path: String,
}

async fn get_settings(State(state): State<AppState>) -> Json<SettingsPayload> {
    Json(SettingsPayload {
        adb_path: state.db.get_setting("adb_path").ok().flatten().unwrap_or_default(),
        android_home: state.db.get_setting("android_home").ok().flatten().unwrap_or_default(),
        appium_path: state.db.get_setting("appium_path").ok().flatten().unwrap_or_default(),
    })
}

async fn save_settings(
    State(state): State<AppState>,
    Json(payload): Json<SettingsPayload>,
) -> TaraResult<Json<SettingsPayload>> {
    state.db.set_setting("adb_path", &payload.adb_path)?;
    state.db.set_setting("android_home", &payload.android_home)?;
    state.db.set_setting("appium_path", &payload.appium_path)?;
    state
        .adb
        .set_custom_adb_path(if payload.adb_path.is_empty() {
            None
        } else {
            Some(payload.adb_path.clone())
        })
        .await;
    Ok(Json(payload))
}

async fn list_projects(State(state): State<AppState>) -> TaraResult<Json<Vec<Project>>> {
    Ok(Json(state.db.list_projects()?))
}

async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<Project>> {
    Ok(Json(state.db.get_project(&id)?))
}

async fn create_project(
    State(state): State<AppState>,
    Json(req): Json<CreateProjectRequest>,
) -> TaraResult<Json<Project>> {
    Ok(Json(state.db.create_project(req)?))
}

async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<CreateProjectRequest>,
) -> TaraResult<Json<Project>> {
    Ok(Json(state.db.update_project(&id, req)?))
}

async fn delete_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<StatusCode> {
    state.db.delete_project(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct ProjectFilterQuery {
    project_id: Option<String>,
}

async fn list_suites(
    State(state): State<AppState>,
    Query(q): Query<ProjectFilterQuery>,
) -> TaraResult<Json<Vec<TestSuite>>> {
    Ok(Json(state.db.list_suites(q.project_id.as_deref())?))
}

async fn create_suite(
    State(state): State<AppState>,
    Json(req): Json<CreateSuiteRequest>,
) -> TaraResult<Json<TestSuite>> {
    Ok(Json(state.db.create_suite(req)?))
}

async fn delete_suite(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<StatusCode> {
    state.db.delete_suite(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn export_yaml(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Response> {
    let suite = state.db.get_suite(&id)?;
    let project = state.db.get_project(&suite.project_id)?;
    let cases = state.db.list_test_cases(Some(&id))?;
    let yaml = export_suite_yaml(&suite, &project, &cases)?;
    Ok((
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("text/yaml; charset=utf-8"),
        )],
        yaml,
    )
        .into_response())
}

#[derive(Deserialize)]
struct ImportYamlBody {
    yaml: String,
}

async fn import_yaml(
    State(state): State<AppState>,
    Path(project_id): Path<String>,
    Json(body): Json<ImportYamlBody>,
) -> TaraResult<Json<Value>> {
    let (suite, cases) = import_suite_yaml(&state.db, &project_id, &body.yaml)?;
    Ok(Json(json!({ "suite": suite, "test_cases": cases })))
}

#[derive(Deserialize)]
struct SuiteFilterQuery {
    suite_id: Option<String>,
}

async fn list_test_cases(
    State(state): State<AppState>,
    Query(q): Query<SuiteFilterQuery>,
) -> TaraResult<Json<Vec<TestCase>>> {
    Ok(Json(state.db.list_test_cases(q.suite_id.as_deref())?))
}

async fn get_test_case(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<TestCase>> {
    Ok(Json(state.db.get_test_case(&id)?))
}

async fn create_test_case(
    State(state): State<AppState>,
    Json(req): Json<UpsertTestCaseRequest>,
) -> TaraResult<Json<TestCase>> {
    Ok(Json(state.db.upsert_test_case(None, req)?))
}

async fn update_test_case(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpsertTestCaseRequest>,
) -> TaraResult<Json<TestCase>> {
    Ok(Json(state.db.upsert_test_case(Some(id), req)?))
}

async fn delete_test_case(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<StatusCode> {
    state.db.delete_test_case(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct CodegenQuery {
    lang: String,
}

async fn codegen_test_case(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<CodegenQuery>,
) -> TaraResult<Json<Value>> {
    let tc = state.db.get_test_case(&id)?;
    let suite = state.db.get_suite(&tc.suite_id)?;
    let project = state.db.get_project(&suite.project_id)?;
    let locators = state.db.list_locators(Some(&project.id))?;
    let code = generate_code(&tc, &project, &locators, &q.lang)?;
    Ok(Json(json!({ "lang": q.lang, "code": code })))
}

async fn list_locators(
    State(state): State<AppState>,
    Query(q): Query<ProjectFilterQuery>,
) -> TaraResult<Json<Vec<LocatorEntry>>> {
    Ok(Json(state.db.list_locators(q.project_id.as_deref())?))
}

async fn create_locator(
    State(state): State<AppState>,
    Json(req): Json<UpsertLocatorRequest>,
) -> TaraResult<Json<LocatorEntry>> {
    Ok(Json(state.db.upsert_locator(None, req)?))
}

async fn update_locator(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpsertLocatorRequest>,
) -> TaraResult<Json<LocatorEntry>> {
    Ok(Json(state.db.upsert_locator(Some(id), req)?))
}

async fn delete_locator(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<StatusCode> {
    state.db.delete_locator(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_environments(
    State(state): State<AppState>,
    Query(q): Query<ProjectFilterQuery>,
) -> TaraResult<Json<Vec<EnvironmentProfile>>> {
    Ok(Json(state.db.list_environments(q.project_id.as_deref())?))
}

async fn create_environment(
    State(state): State<AppState>,
    Json(req): Json<UpsertEnvironmentRequest>,
) -> TaraResult<Json<EnvironmentProfile>> {
    Ok(Json(state.db.upsert_environment(None, req)?))
}

async fn update_environment(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpsertEnvironmentRequest>,
) -> TaraResult<Json<EnvironmentProfile>> {
    Ok(Json(state.db.upsert_environment(Some(id), req)?))
}

async fn delete_environment(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<StatusCode> {
    state.db.delete_environment(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_execution_profiles(
    State(state): State<AppState>,
) -> TaraResult<Json<Vec<ExecutionProfile>>> {
    Ok(Json(state.db.list_execution_profiles()?))
}

async fn create_execution_profile(
    State(state): State<AppState>,
    Json(req): Json<UpsertExecutionProfileRequest>,
) -> TaraResult<Json<ExecutionProfile>> {
    Ok(Json(state.db.upsert_execution_profile(None, req)?))
}

async fn update_execution_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<UpsertExecutionProfileRequest>,
) -> TaraResult<Json<ExecutionProfile>> {
    Ok(Json(state.db.upsert_execution_profile(Some(id), req)?))
}

async fn delete_execution_profile(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<StatusCode> {
    state.db.delete_execution_profile(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_devices(State(state): State<AppState>) -> Json<Vec<DeviceInfo>> {
    Json(state.adb.list_devices(true).await)
}

#[derive(Deserialize)]
struct ConnectDeviceReq {
    #[serde(default)]
    target: String,
}

async fn connect_adb_device(
    State(state): State<AppState>,
    Json(req): Json<ConnectDeviceReq>,
) -> TaraResult<Json<Value>> {
    let trimmed = req.target.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("mumu") {
        let outputs = state.adb.auto_connect_mumu().await?;
        Ok(Json(json!({ "ok": true, "outputs": outputs })))
    } else {
        let output = state.adb.connect_device(trimmed).await?;
        Ok(Json(json!({ "ok": true, "outputs": [output] })))
    }
}

async fn disconnect_adb_device(
    State(state): State<AppState>,
    Path(udid): Path<String>,
) -> TaraResult<Json<Value>> {
    let output = state.adb.disconnect_device(&udid).await?;
    Ok(Json(json!({ "ok": true, "output": output })))
}

#[derive(Deserialize)]
struct InstallApkReq {
    apk_id: String,
}

async fn install_apk_on_device(
    State(state): State<AppState>,
    Path(udid): Path<String>,
    Json(req): Json<InstallApkReq>,
) -> TaraResult<Json<Value>> {
    let apk = state.db.get_apk(&req.apk_id)?;
    let msg = state
        .adb
        .install_apk(&udid, std::path::Path::new(&apk.file_path))
        .await?;
    Ok(Json(json!({ "ok": true, "output": msg })))
}

#[derive(Deserialize)]
struct UninstallReq {
    package_name: String,
}

async fn uninstall_on_device(
    State(state): State<AppState>,
    Path(udid): Path<String>,
    Json(req): Json<UninstallReq>,
) -> TaraResult<Json<Value>> {
    let msg = state.adb.uninstall_package(&udid, &req.package_name).await?;
    Ok(Json(json!({ "ok": true, "output": msg })))
}

async fn get_logcat(
    State(state): State<AppState>,
    Path(udid): Path<String>,
) -> TaraResult<Json<Vec<String>>> {
    Ok(Json(state.adb.read_logcat_tail(&udid, 120).await?))
}

#[derive(Deserialize)]
struct LogcatStartReq {
    #[serde(default)]
    tag_filter: Option<String>,
}

async fn start_logcat(
    State(state): State<AppState>,
    Path(udid): Path<String>,
    Json(req): Json<LogcatStartReq>,
) -> TaraResult<Json<Value>> {
    state
        .adb
        .start_logcat_stream(udid, req.tag_filter, state.tx.clone())
        .await?;
    Ok(Json(json!({ "ok": true })))
}

async fn stop_logcat(
    State(state): State<AppState>,
    Path(udid): Path<String>,
) -> Json<Value> {
    state.adb.stop_logcat_stream(&udid).await;
    Json(json!({ "ok": true }))
}

async fn list_apks(State(state): State<AppState>) -> TaraResult<Json<Vec<ApkArtifact>>> {
    Ok(Json(state.db.list_apks()?))
}

async fn upload_apk(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> TaraResult<Json<ApkArtifact>> {
    let mut filename = String::new();
    let mut bytes = Vec::new();
    let mut package_name = String::from("com.example.app");
    let mut version_name = String::from("1.0.0");

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| TaraError::Validation(e.to_string()))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "file" {
            filename = field
                .file_name()
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("app-{}.apk", Uuid::new_v4()));
            bytes = field
                .bytes()
                .await
                .map_err(|e| TaraError::Validation(e.to_string()))?
                .to_vec();
        } else if name == "package_name" {
            package_name = field.text().await.unwrap_or_default();
        } else if name == "version_name" {
            version_name = field.text().await.unwrap_or_default();
        }
    }

    if bytes.is_empty() {
        return Err(TaraError::Validation("APK file field is empty".into()));
    }

    let id = Uuid::new_v4().to_string();
    let safe_name = std::path::Path::new(&filename)
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("app.apk")
        .to_string();
    let disk_path = state.config.apks_dir.join(format!("{id}_{safe_name}"));
    tokio::fs::write(&disk_path, &bytes).await?;

    let artifact = ApkArtifact {
        id,
        filename: safe_name,
        file_path: disk_path.to_string_lossy().to_string(),
        file_size_bytes: bytes.len() as u64,
        package_name,
        version_name,
        uploaded_at: Utc::now().to_rfc3339(),
    };
    Ok(Json(state.db.insert_apk(artifact)?))
}

async fn delete_apk(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<StatusCode> {
    if let Ok(apk) = state.db.get_apk(&id) {
        let _ = tokio::fs::remove_file(&apk.file_path).await;
    }
    state.db.delete_apk(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_appium_servers(State(state): State<AppState>) -> Json<Vec<AppiumServerStatus>> {
    Json(state.appium_servers.list_servers().await)
}

async fn upsert_appium_server(
    State(state): State<AppState>,
    Json(cfg): Json<AppiumServerConfig>,
) -> Json<AppiumServerStatus> {
    Json(state.appium_servers.upsert_server(cfg).await)
}

async fn delete_appium_server(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<StatusCode> {
    state.appium_servers.delete_server(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn start_appium_server(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<AppiumServerStatus>> {
    let custom_appium = state.db.get_setting("appium_path").ok().flatten();
    let android_home = state.db.get_setting("android_home").ok().flatten();
    let adb_path = state.db.get_setting("adb_path").ok().flatten();
    let status = state
        .appium_servers
        .start_server(&id, custom_appium, android_home, adb_path, state.tx.clone())
        .await?;
    Ok(Json(status))
}

async fn stop_appium_server(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<AppiumServerStatus>> {
    Ok(Json(state.appium_servers.stop_server(&id).await?))
}

async fn probe_appium_server(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<Value>> {
    let list = state.appium_servers.list_servers().await;
    let srv = list
        .into_iter()
        .find(|s| s.config.id == id)
        .ok_or_else(|| TaraError::NotFound(format!("Appium server {id}")))?;
    let reachable = AppiumServerManager::probe_url_status(&srv.url).await;
    Ok(Json(json!({ "id": id, "url": srv.url, "reachable": reachable })))
}

#[derive(Deserialize)]
struct StartInspectorReq {
    execution_profile_id: String,
    #[serde(default)]
    project_id: Option<String>,
    #[serde(default)]
    device_udid: Option<String>,
    #[serde(default)]
    attach_only: bool,
}

#[derive(Serialize)]
struct InspectorSessionInfo {
    session_id: String,
    device_udid: String,
    provider: ProviderKind,
}

async fn start_inspector_session(
    State(state): State<AppState>,
    Json(req): Json<StartInspectorReq>,
) -> TaraResult<Json<InspectorSessionInfo>> {
    let profile = state.db.get_execution_profile(&req.execution_profile_id)?;
    let project = if req.attach_only {
        None
    } else {
        match &req.project_id {
            Some(pid) if !pid.trim().is_empty() => Some(state.db.get_project(pid)?),
            _ => None,
        }
    };
    let udid = req
        .device_udid
        .unwrap_or_else(|| "virtual-pixel-8".to_string());

    let driver: Box<dyn DriverSession> = if profile.provider == ProviderKind::VirtualSimulator
        || udid.starts_with("virtual-")
    {
        Box::new(VirtualSimulatorSession::new(udid.clone()))
    } else {
        let vars = HashMap::new();
        let caps = build_w3c_capabilities(&profile, project.as_ref(), Some(&udid), &vars);
        let url = build_server_url(&profile, &vars);
        let pkg = project.and_then(|p| {
            if p.app_package.is_empty() {
                None
            } else {
                Some(p.app_package)
            }
        });
        Box::new(AppiumHttpSession::connect(&url, caps, udid.clone(), pkg).await?)
    };

    let sid = driver.session_id().to_string();
    state
        .inspector_sessions
        .lock()
        .await
        .insert(sid.clone(), Arc::new(driver));

    Ok(Json(InspectorSessionInfo {
        session_id: sid,
        device_udid: udid,
        provider: profile.provider,
    }))
}

async fn close_inspector_session(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<Value>> {
    if let Some(driver) = state.inspector_sessions.lock().await.remove(&id) {
        let _ = driver.quit().await;
    }
    Ok(Json(json!({ "ok": true })))
}

#[derive(Serialize)]
struct InspectorSnapshotPayload {
    screenshot_base64: String,
    page_source: String,
    parsed: InspectorSnapshot,
    contexts: Vec<String>,
    current_context: String,
}

async fn get_inspector_driver(
    state: &AppState,
    id: &str,
) -> TaraResult<Arc<Box<dyn DriverSession>>> {
    state
        .inspector_sessions
        .lock()
        .await
        .get(id)
        .cloned()
        .ok_or_else(|| TaraError::NotFound(format!("Inspector session {id}")))
}

async fn inspector_snapshot(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<InspectorSnapshotPayload>> {
    let driver = get_inspector_driver(&state, &id).await?;
    let png_bytes = driver.screenshot_png().await?;
    let source = driver.page_source().await?;
    let parsed = parse_ui_source(&source)?;
    let contexts = driver
        .get_contexts()
        .await
        .unwrap_or_else(|_| vec!["NATIVE_APP".into()]);
    let current_context = driver
        .get_current_context()
        .await
        .unwrap_or_else(|_| "NATIVE_APP".into());
    let screenshot_base64 = base64::engine::general_purpose::STANDARD.encode(png_bytes);

    Ok(Json(InspectorSnapshotPayload {
        screenshot_base64,
        page_source: source,
        parsed,
        contexts,
        current_context,
    }))
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum InspectorActionReq {
    TapCoordinates {
        x: i32,
        y: i32,
    },
    TapElement {
        strategy: LocatorStrategy,
        selector: String,
    },
    TypeElement {
        strategy: LocatorStrategy,
        selector: String,
        text: String,
    },
    Swipe {
        direction: SwipeDirection,
    },
    PressBack,
    SwitchContext {
        context_name: String,
    },
    ResetApp,
}

async fn inspector_action(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<InspectorActionReq>,
) -> TaraResult<Json<Value>> {
    let driver = get_inspector_driver(&state, &id).await?;
    match req {
        InspectorActionReq::TapCoordinates { x, y } => driver.tap_coordinates(x, y).await?,
        InspectorActionReq::TapElement { strategy, selector } => {
            let el = driver.find_element(&strategy, &selector).await?;
            driver.click_element(&el).await?;
        }
        InspectorActionReq::TypeElement {
            strategy,
            selector,
            text,
        } => {
            let el = driver.find_element(&strategy, &selector).await?;
            driver.send_keys(&el, &text).await?;
        }
        InspectorActionReq::Swipe { direction } => {
            driver.swipe(&direction, 0.55, 350).await?;
        }
        InspectorActionReq::PressBack => driver.press_keycode(4).await?,
        InspectorActionReq::SwitchContext { context_name } => {
            driver.switch_context(&context_name).await?;
        }
        InspectorActionReq::ResetApp => driver.launch_app(None).await?,
    }
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
struct TestLocatorReq {
    strategy: LocatorStrategy,
    selector: String,
}

#[derive(Serialize)]
struct TestLocatorResp {
    count: usize,
    matches: Vec<MatchedNodeSummary>,
}

async fn inspector_test_locator(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(req): Json<TestLocatorReq>,
) -> TaraResult<Json<TestLocatorResp>> {
    let driver = get_inspector_driver(&state, &id).await?;
    let source = driver.page_source().await?;
    let parsed = parse_ui_source(&source)?;
    let matches = match_nodes(&parsed.root, &req.strategy, &req.selector);
    Ok(Json(TestLocatorResp {
        count: matches.len(),
        matches,
    }))
}

async fn start_run(
    State(state): State<AppState>,
    Json(req): Json<StartRunRequest>,
) -> TaraResult<Json<TestRun>> {
    Ok(Json(state.engine.start_run(req).await?))
}

async fn list_runs(State(state): State<AppState>) -> TaraResult<Json<Vec<TestRun>>> {
    Ok(Json(state.db.list_runs(50)?))
}

async fn get_run(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<TestRun>> {
    Ok(Json(state.db.get_run(&id)?))
}

async fn abort_run(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<Value> {
    let aborted = state.engine.abort_run(&id).await;
    Json(json!({ "aborted": aborted }))
}

async fn export_run_html(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Html<String>> {
    let run = state.db.get_run(&id)?;
    let project_name = state
        .db
        .get_project(&run.project_id)
        .map(|p| p.name)
        .unwrap_or_else(|_| "TARA Project".into());
    Ok(Html(export_html_report(
        &run,
        &project_name,
        &state.config.artifacts_dir,
    )))
}

async fn export_run_junit(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Response> {
    let run = state.db.get_run(&id)?;
    let xml = export_junit_xml(&run);
    Ok((
        [(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/xml; charset=utf-8"),
        )],
        xml,
    )
        .into_response())
}

async fn export_run_allure(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> TaraResult<Json<Value>> {
    let run = state.db.get_run(&id)?;
    Ok(Json(export_allure_json(&run)))
}

#[derive(Deserialize)]
struct CicdQuery {
    provider: Option<String>,
    suite_id: Option<String>,
    profile_id: Option<String>,
}

async fn cicd_template(Query(q): Query<CicdQuery>) -> Json<Value> {
    let provider = q.provider.as_deref().unwrap_or("github");
    let suite_id = q.suite_id.as_deref().unwrap_or("<SUITE_ID>");
    let profile_id = q.profile_id.as_deref().unwrap_or("profile-local-appium");
    Json(json!({
        "provider": provider,
        "content": generate_cicd_template(provider, suite_id, profile_id)
    }))
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_ws(socket, state))
}

async fn handle_ws(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.tx.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(evt) = rx.recv().await {
            if let Ok(json_str) = serde_json::to_string(&evt)
                && sender.send(Message::Text(json_str.into())).await.is_err()
            {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if matches!(msg, Message::Close(_)) {
            break;
        }
    }

    send_task.abort();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use tempfile::TempDir;
    use tower::ServiceExt;

    #[tokio::test]
    async fn api_serves_health_projects_and_runs_suite() {
        let tmp = TempDir::new().unwrap();
        let config = AppConfig::from_root(tmp.path(), "127.0.0.1".into(), 0).unwrap();
        let db = Database::open(&config.db_path).unwrap();
        let (tx, _) = broadcast::channel(64);
        let engine = TestEngine::new(config.clone(), db.clone(), tx.clone());
        let state = AppState {
            config,
            db,
            adb: AdbManager::new(),
            appium_servers: AppiumServerManager::new(),
            engine,
            tx,
            inspector_sessions: Arc::new(Mutex::new(HashMap::new())),
        };
        let app = build_router(state);

        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/api/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);

        let resp2 = app
            .oneshot(
                Request::builder()
                    .uri("/api/projects")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp2.status(), StatusCode::OK);
    }
}
