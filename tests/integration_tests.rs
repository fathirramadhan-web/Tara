use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use tara::api::{AppState, build_router};
use tara::config::AppConfig;
use tara::db::Database;
use tara::engine::TestEngine;
use tara::managers::adb::AdbManager;
use tara::managers::appium_server::AppiumServerManager;
use tara::reports::generate_code;
use tempfile::TempDir;
use tokio::sync::{Mutex, broadcast};
use tower::ServiceExt;

fn build_test_app() -> (TempDir, axum::Router, Database) {
    let tmp = TempDir::new().unwrap();
    let config = AppConfig::from_root(tmp.path(), "127.0.0.1".into(), 0).unwrap();
    let db = Database::open(&config.db_path).unwrap();
    let (tx, _) = broadcast::channel(64);
    let engine = TestEngine::new(config.clone(), db.clone(), tx.clone());
    let state = AppState {
        config,
        db: db.clone(),
        adb: AdbManager::new(),
        appium_servers: AppiumServerManager::new(),
        engine,
        tx,
        inspector_sessions: Arc::new(Mutex::new(HashMap::new())),
    };
    (tmp, build_router(state), db)
}

#[tokio::test]
async fn full_inspector_yaml_import_and_codegen_workflow() {
    let (_tmp, app, db) = build_test_app();
    let projects = db.list_projects().unwrap();
    let project = &projects[0];

    let yaml = std::fs::read_to_string("samples/smoke_suite.yaml").unwrap();
    let import_body = json!({ "yaml": yaml }).to_string();

    let import_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/projects/{}/import/yaml", project.id))
                .header("content-type", "application/json")
                .body(Body::from(import_body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(import_resp.status(), StatusCode::OK);

    let cases = db.list_test_cases(None).unwrap();
    let wdio_code = generate_code(&cases[0], project, &[], "wdio_ts").unwrap();
    assert!(wdio_code.contains("webdriverio"));
    let py_code = generate_code(&cases[0], project, &[], "appium_python").unwrap();
    assert!(py_code.contains("UiAutomator2Options"));

    let sess_req = json!({
        "execution_profile_id": "profile-virtual-sim",
        "project_id": project.id,
        "device_udid": "virtual-pixel-8"
    })
    .to_string();
    let sess_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/inspector/session")
                .header("content-type", "application/json")
                .body(Body::from(sess_req))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess_resp.status(), StatusCode::OK);
    let sess_bytes = axum::body::to_bytes(sess_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let sess_json: Value = serde_json::from_slice(&sess_bytes).unwrap();
    let sid = sess_json["session_id"].as_str().unwrap();

    let snap_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/inspector/session/{sid}/snapshot"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(snap_resp.status(), StatusCode::OK);
    let snap_bytes = axum::body::to_bytes(snap_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let snap_json: Value = serde_json::from_slice(&snap_bytes).unwrap();
    assert!(snap_json["parsed"]["total_nodes"].as_u64().unwrap() >= 5);

    let loc_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/inspector/session/{sid}/test-locator"))
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "strategy": "accessibility_id",
                        "selector": "Sign In Button"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(loc_resp.status(), StatusCode::OK);
    let loc_bytes = axum::body::to_bytes(loc_resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let loc_json: Value = serde_json::from_slice(&loc_bytes).unwrap();
    assert_eq!(loc_json["count"].as_u64().unwrap(), 1);
}
