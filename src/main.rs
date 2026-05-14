use clap::{Parser, Subcommand};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tara::api::{AppState, build_router};
use tara::config::AppConfig;
use tara::db::Database;
use tara::engine::{StartRunRequest, TestEngine};
use tara::managers::adb::AdbManager;
use tara::managers::appium_server::AppiumServerManager;
use tara::managers::doctor::run_doctor;
use tara::models::RunStatus;
use tara::reports::{export_allure_json, export_html_report, export_junit_xml};
use tokio::net::TcpListener;
use tokio::sync::{Mutex, broadcast};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(
    name = "tara",
    version,
    about = "TARA — Test Android Releases Automatically (Rust + Appium 2 Automation Platform)"
)]
struct Cli {
    #[arg(long, global = true, default_value = ".")]
    workspace: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(about = "Start the TARA Web Platform and REST/WebSocket API server")]
    Serve {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8080)]
        port: u16,
    },
    #[command(about = "Run a test suite or project headlessly for CI/CD pipelines")]
    Run {
        #[arg(long)]
        project: Option<String>,
        #[arg(long)]
        suite: Option<String>,
        #[arg(long, default_value = "profile-virtual-sim")]
        profile: String,
        #[arg(long)]
        env: Option<String>,
        #[arg(long)]
        device: Vec<String>,
        #[arg(long, default_value_t = 1)]
        parallel: usize,
        #[arg(long)]
        junit: Option<PathBuf>,
        #[arg(long)]
        html: Option<PathBuf>,
        #[arg(long)]
        allure: Option<PathBuf>,
    },
    #[command(about = "Check local Rust, Node, Java, Android SDK, ADB, and Appium 2 readiness")]
    Doctor,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Serve { host, port } => {
            let config = AppConfig::from_root(&cli.workspace, host.clone(), port)?;
            let db = Database::open(&config.db_path)?;
            let adb = AdbManager::new();
            if let Ok(Some(adb_path)) = db.get_setting("adb_path")
                && !adb_path.trim().is_empty()
            {
                adb.set_custom_adb_path(Some(adb_path)).await;
            }
            let (tx, _) = broadcast::channel(512);
            let engine = TestEngine::new(config.clone(), db.clone(), tx.clone());
            let state = AppState {
                config,
                db,
                adb,
                appium_servers: AppiumServerManager::new(),
                engine,
                tx,
                inspector_sessions: Arc::new(Mutex::new(HashMap::new())),
            };
            let app = build_router(state);
            let addr = format!("{host}:{port}");
            let listener = TcpListener::bind(&addr).await?;
            tracing::info!("TARA Web Platform listening on http://{addr}");
            axum::serve(listener, app).await?;
        }
        Commands::Run {
            project,
            suite,
            profile,
            env,
            device,
            parallel,
            junit,
            html,
            allure,
        } => {
            let config = AppConfig::from_root(&cli.workspace, "127.0.0.1".into(), 0)?;
            let db = Database::open(&config.db_path)?;
            let (tx, _) = broadcast::channel(256);
            let engine = TestEngine::new(config.clone(), db.clone(), tx);

            let project_id = match project {
                Some(id) => id,
                None => db
                    .list_projects()?
                    .into_iter()
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("No projects found in database"))?
                    .id,
            };

            let run = engine
                .run_blocking(StartRunRequest {
                    project_id: project_id.clone(),
                    suite_id: suite,
                    test_case_ids: None,
                    execution_profile_id: profile,
                    environment_id: env,
                    device_udids: device,
                    parallel_workers: parallel,
                    trigger: "cli".into(),
                })
                .await?;

            println!(
                "TARA Run {} finished: status={:?} total={} passed={} failed={} duration={}ms",
                run.id, run.status, run.total_cases, run.passed_cases, run.failed_cases, run.duration_ms
            );

            if let Some(junit_path) = junit {
                if let Some(parent) = junit_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&junit_path, export_junit_xml(&run))?;
                println!("Wrote JUnit XML to {}", junit_path.display());
            }

            if let Some(html_path) = html {
                if let Some(parent) = html_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let proj_name = db
                    .get_project(&project_id)
                    .map(|p| p.name)
                    .unwrap_or_else(|_| "TARA Project".into());
                std::fs::write(
                    &html_path,
                    export_html_report(&run, &proj_name, &config.artifacts_dir),
                )?;
                println!("Wrote HTML report to {}", html_path.display());
            }

            if let Some(allure_path) = allure {
                if let Some(parent) = allure_path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(
                    &allure_path,
                    serde_json::to_string_pretty(&export_allure_json(&run))?,
                )?;
                println!("Wrote Allure JSON to {}", allure_path.display());
            }

            if run.status != RunStatus::Passed {
                std::process::exit(1);
            }
        }
        Commands::Doctor => {
            let config = AppConfig::from_root(&cli.workspace, "127.0.0.1".into(), 0)?;
            let db = Database::open(&config.db_path)?;
            let custom_adb = db.get_setting("adb_path").ok().flatten();
            let custom_sdk = db.get_setting("android_home").ok().flatten();
            let report = run_doctor(custom_adb.as_deref(), custom_sdk.as_deref()).await;
            println!("TARA Environment Doctor");
            println!("=======================");
            for check in &report.checks {
                let badge = if check.ok { "[OK]" } else { "[MISSING]" };
                println!("{badge:10} {:30} {}", check.name, check.version_or_path);
                if !check.ok {
                    println!("           -> {}", check.hint);
                }
            }
            println!(
                "\nLocal Appium Ready: {} | Virtual Simulator Ready: {}",
                report.ready_for_local_appium, report.ready_for_virtual_simulator
            );
        }
    }

    Ok(())
}
