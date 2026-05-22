use crate::appium::capabilities::{build_server_url, build_w3c_capabilities, interpolate_template};
use crate::appium::client::AppiumHttpSession;
use crate::appium::simulator::VirtualSimulatorSession;
use crate::appium::DriverSession;
use crate::config::AppConfig;
use crate::db::Database;
use crate::error::{TaraError, TaraResult};
use crate::models::{
    ExecutionProfile, LiveEvent, LocatorEntry, LocatorStrategy, Project, ProviderKind, RunStatus,
    StepAction, StepResult, TestCase, TestRun, TestRunItem, TestStep,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, Semaphore, broadcast};
use tokio::task::JoinSet;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StartRunRequest {
    pub project_id: String,
    #[serde(default)]
    pub suite_id: Option<String>,
    #[serde(default)]
    pub test_case_ids: Option<Vec<String>>,
    pub execution_profile_id: String,
    #[serde(default)]
    pub environment_id: Option<String>,
    #[serde(default)]
    pub device_udids: Vec<String>,
    #[serde(default = "default_parallel")]
    pub parallel_workers: usize,
    #[serde(default = "default_trigger")]
    pub trigger: String,
}

fn default_parallel() -> usize {
    1
}

fn default_trigger() -> String {
    "manual".to_string()
}

#[derive(Clone)]
pub struct TestEngine {
    config: AppConfig,
    db: Database,
    tx: broadcast::Sender<LiveEvent>,
    abort_flags: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
}

#[derive(Clone)]
struct JobSpec {
    case: TestCase,
    device_udid: String,
    data_row_index: Option<usize>,
    variables: HashMap<String, String>,
}

impl TestEngine {
    pub fn new(config: AppConfig, db: Database, tx: broadcast::Sender<LiveEvent>) -> Self {
        Self {
            config,
            db,
            tx,
            abort_flags: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn abort_run(&self, run_id: &str) -> bool {
        let guard = self.abort_flags.lock().await;
        if let Some(flag) = guard.get(run_id) {
            flag.store(true, Ordering::SeqCst);
            true
        } else {
            false
        }
    }

    pub async fn start_run(&self, req: StartRunRequest) -> TaraResult<TestRun> {
        let (run, jobs, project, profile, locators, abort_flag) =
            self.prepare_run(req).await?;

        let engine = self.clone();
        let run_clone = run.clone();
        tokio::spawn(async move {
            let _ = engine
                .execute_run(run_clone, jobs, project, profile, locators, abort_flag)
                .await;
        });

        Ok(run)
    }

    pub async fn run_blocking(&self, req: StartRunRequest) -> TaraResult<TestRun> {
        let (run, jobs, project, profile, locators, abort_flag) =
            self.prepare_run(req).await?;
        self.execute_run(run, jobs, project, profile, locators, abort_flag)
            .await
    }

    async fn prepare_run(
        &self,
        req: StartRunRequest,
    ) -> TaraResult<(
        TestRun,
        Vec<JobSpec>,
        Project,
        ExecutionProfile,
        Vec<LocatorEntry>,
        Arc<AtomicBool>,
    )> {
        let project = self.db.get_project(&req.project_id)?;
        let profile = self.db.get_execution_profile(&req.execution_profile_id)?;
        let locators = self.db.list_locators(Some(&project.id))?;

        let base_vars = if let Some(env_id) = &req.environment_id {
            self.db.get_environment(env_id)?.variables
        } else {
            HashMap::new()
        };

        let mut cases = Vec::new();
        if let Some(ids) = &req.test_case_ids
            && !ids.is_empty()
        {
            for id in ids {
                cases.push(self.db.get_test_case(id)?);
            }
        } else if let Some(sid) = &req.suite_id {
            cases = self.db.list_test_cases(Some(sid))?;
        } else {
            for s in self.db.list_suites(Some(&project.id))? {
                cases.extend(self.db.list_test_cases(Some(&s.id))?);
            }
        }

        if cases.is_empty() {
            return Err(TaraError::Validation(
                "No test cases found for the selected project or suite".into(),
            ));
        }

        let devices = if req.device_udids.is_empty() {
            match profile.provider {
                ProviderKind::VirtualSimulator => vec!["virtual-pixel-8".to_string()],
                _ => vec!["default-device".to_string()],
            }
        } else {
            req.device_udids.clone()
        };

        let mut jobs = Vec::new();
        for device_udid in &devices {
            for case in &cases {
                if case.dataset.is_empty() {
                    jobs.push(JobSpec {
                        case: case.clone(),
                        device_udid: device_udid.clone(),
                        data_row_index: None,
                        variables: base_vars.clone(),
                    });
                } else {
                    for (idx, row) in case.dataset.iter().enumerate() {
                        let mut merged = base_vars.clone();
                        for (k, v) in row {
                            merged.insert(k.clone(), v.clone());
                        }
                        jobs.push(JobSpec {
                            case: case.clone(),
                            device_udid: device_udid.clone(),
                            data_row_index: Some(idx),
                            variables: merged,
                        });
                    }
                }
            }
        }

        let run_id = Uuid::new_v4().to_string();
        self.config.ensure_run_artifact_dir(&run_id)?;

        let run = TestRun {
            id: run_id.clone(),
            project_id: project.id.clone(),
            suite_id: req.suite_id,
            execution_profile_id: profile.id.clone(),
            environment_id: req.environment_id,
            trigger: req.trigger,
            status: RunStatus::Running,
            parallel_workers: req.parallel_workers.clamp(1, 8),
            total_cases: jobs.len(),
            passed_cases: 0,
            failed_cases: 0,
            duration_ms: 0,
            device_udids: devices,
            started_at: Utc::now().to_rfc3339(),
            finished_at: None,
            items: vec![],
        };
        self.db.insert_run(&run)?;

        let abort_flag = Arc::new(AtomicBool::new(false));
        self.abort_flags
            .lock()
            .await
            .insert(run_id, abort_flag.clone());

        let _ = self.tx.send(LiveEvent::RunUpdated { run: run.clone() });

        Ok((run, jobs, project, profile, locators, abort_flag))
    }

    async fn execute_run(
        &self,
        mut run: TestRun,
        jobs: Vec<JobSpec>,
        project: Project,
        profile: ExecutionProfile,
        locators: Vec<LocatorEntry>,
        abort_flag: Arc<AtomicBool>,
    ) -> TaraResult<TestRun> {
        let start = Instant::now();
        let sem = Arc::new(Semaphore::new(run.parallel_workers));
        let mut join_set = JoinSet::new();

        for job in jobs {
            let permit = sem.clone().acquire_owned().await.map_err(|_| {
                TaraError::Internal("Parallel execution semaphore closed".into())
            })?;
            let engine = self.clone();
            let run_id = run.id.clone();
            let proj = project.clone();
            let prof = profile.clone();
            let locs = locators.clone();
            let flag = abort_flag.clone();

            join_set.spawn(async move {
                let _permit = permit;
                engine
                    .execute_job(&run_id, job, &proj, &prof, &locs, flag)
                    .await
            });
        }

        let mut items = Vec::new();
        while let Some(res) = join_set.join_next().await {
            if let Ok(Ok(item)) = res {
                if item.status == RunStatus::Passed {
                    run.passed_cases += 1;
                } else {
                    run.failed_cases += 1;
                }
                items.push(item);
                let _ = self.db.update_run(&run);
                let _ = self.tx.send(LiveEvent::RunUpdated { run: run.clone() });
            }
        }

        run.duration_ms = start.elapsed().as_millis() as u64;
        run.finished_at = Some(Utc::now().to_rfc3339());
        run.status = if abort_flag.load(Ordering::SeqCst) {
            RunStatus::Aborted
        } else if run.failed_cases == 0 {
            RunStatus::Passed
        } else if run.passed_cases > 0 {
            RunStatus::Partial
        } else {
            RunStatus::Failed
        };
        run.items = items;
        self.db.update_run(&run)?;

        self.abort_flags.lock().await.remove(&run.id);
        let _ = self.tx.send(LiveEvent::RunUpdated { run: run.clone() });

        Ok(run)
    }

    async fn execute_job(
        &self,
        run_id: &str,
        job: JobSpec,
        project: &Project,
        profile: &ExecutionProfile,
        locators: &[LocatorEntry],
        abort_flag: Arc<AtomicBool>,
    ) -> TaraResult<TestRunItem> {
        let item_id = Uuid::new_v4().to_string();
        let max_attempts = job.case.retry_count + 1;
        let case_display = match job.data_row_index {
            Some(idx) => format!("{} [Row #{}]", job.case.name, idx + 1),
            None => job.case.name.clone(),
        };

        let mut final_item = TestRunItem {
            id: item_id.clone(),
            run_id: run_id.to_string(),
            test_case_id: job.case.id.clone(),
            test_case_name: case_display.clone(),
            device_udid: job.device_udid.clone(),
            data_row_index: job.data_row_index,
            attempt: 1,
            status: RunStatus::Running,
            duration_ms: 0,
            error_message: None,
            video_path: None,
            step_results: vec![],
            started_at: Utc::now().to_rfc3339(),
            finished_at: None,
        };
        let _ = self.db.upsert_run_item(&final_item);

        for attempt in 1..=max_attempts {
            if abort_flag.load(Ordering::SeqCst) {
                final_item.status = RunStatus::Aborted;
                final_item.error_message = Some("Run aborted by user".into());
                break;
            }

            final_item.attempt = attempt;
            final_item.step_results.clear();
            final_item.error_message = None;
            let case_start = Instant::now();

            self.emit_log(
                run_id,
                &job.case.id,
                &job.device_udid,
                "INFO",
                &format!(
                    "Starting '{}' (attempt {attempt}/{max_attempts}) on {}",
                    case_display, job.device_udid
                ),
            );

            let session_res = self
                .create_session(profile, project, &job.device_udid, &job.variables)
                .await;

            let session = match session_res {
                Ok(s) => s,
                Err(err) => {
                    final_item.status = RunStatus::Failed;
                    final_item.error_message = Some(err.to_string());
                    final_item.duration_ms = case_start.elapsed().as_millis() as u64;
                    self.emit_log(
                        run_id,
                        &job.case.id,
                        &job.device_udid,
                        "ERROR",
                        &format!("Session failed: {err}"),
                    );
                    continue;
                }
            };

            if profile.record_video {
                let _ = session.start_recording_screen().await;
            }

            let mut all_passed = true;
            for (step_idx, step) in job.case.steps.iter().enumerate() {
                if abort_flag.load(Ordering::SeqCst) {
                    all_passed = false;
                    final_item.status = RunStatus::Aborted;
                    break;
                }
                if step.disabled {
                    continue;
                }

                let step_res = self
                    .execute_step(
                        run_id,
                        &item_id,
                        step_idx,
                        step,
                        session.as_ref(),
                        locators,
                        &job.variables,
                        profile.screenshot_on_fail,
                    )
                    .await;

                let step_failed = step_res.status == RunStatus::Failed;
                if step_failed {
                    final_item.error_message = Some(step_res.message.clone());
                }
                final_item.step_results.push(step_res.clone());
                let _ = self.db.upsert_run_item(&final_item);
                let _ = self.tx.send(LiveEvent::StepUpdate {
                    run_id: run_id.to_string(),
                    item_id: item_id.clone(),
                    step_result: step_res,
                });

                if step_failed && !step.continue_on_fail {
                    all_passed = false;
                    break;
                }
            }

            if profile.record_video
                && let Ok(Some(video_bytes)) = session.stop_recording_screen().await
            {
                let rel = format!("{run_id}/{item_id}_attempt_{attempt}.mp4");
                let abs = self.config.artifacts_dir.join(&rel);
                if tokio::fs::write(&abs, &video_bytes).await.is_ok() {
                    final_item.video_path = Some(format!("/artifacts/{rel}"));
                }
            }

            let _ = session.quit().await;

            final_item.duration_ms = case_start.elapsed().as_millis() as u64;
            if abort_flag.load(Ordering::SeqCst) {
                final_item.status = RunStatus::Aborted;
                break;
            } else if all_passed {
                final_item.status = RunStatus::Passed;
                self.emit_log(
                    run_id,
                    &job.case.id,
                    &job.device_udid,
                    "INFO",
                    &format!("Passed '{}' in {}ms", case_display, final_item.duration_ms),
                );
                break;
            } else {
                final_item.status = RunStatus::Failed;
                self.emit_log(
                    run_id,
                    &job.case.id,
                    &job.device_udid,
                    "ERROR",
                    &format!(
                        "Failed '{}' on attempt {attempt}: {}",
                        case_display,
                        final_item.error_message.as_deref().unwrap_or("Unknown error")
                    ),
                );
            }
        }

        final_item.finished_at = Some(Utc::now().to_rfc3339());
        let _ = self.db.upsert_run_item(&final_item);
        Ok(final_item)
    }

    async fn create_session(
        &self,
        profile: &ExecutionProfile,
        project: &Project,
        device_udid: &str,
        vars: &HashMap<String, String>,
    ) -> TaraResult<Box<dyn DriverSession>> {
        if profile.provider == ProviderKind::VirtualSimulator
            || device_udid.starts_with("virtual-")
        {
            return Ok(Box::new(VirtualSimulatorSession::new(
                device_udid.to_string(),
            )));
        }

        let caps = build_w3c_capabilities(profile, Some(project), Some(device_udid), vars);
        let url = build_server_url(profile, vars);
        let pkg = if project.app_package.trim().is_empty() {
            None
        } else {
            Some(project.app_package.clone())
        };
        let session =
            AppiumHttpSession::connect(&url, caps, device_udid.to_string(), pkg).await?;
        Ok(Box::new(session))
    }

    #[allow(clippy::too_many_arguments)]
    async fn execute_step(
        &self,
        run_id: &str,
        item_id: &str,
        step_idx: usize,
        step: &TestStep,
        session: &dyn DriverSession,
        locators: &[LocatorEntry],
        vars: &HashMap<String, String>,
        screenshot_on_fail: bool,
    ) -> StepResult {
        let start = Instant::now();
        let action_type = serde_json::to_value(&step.action)
            .ok()
            .and_then(|v| v["type"].as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "step".into());

        let step_timeout = Duration::from_millis(
            step.timeout_ms.unwrap_or(self.config.default_step_timeout_ms),
        );

        let exec_res = tokio::time::timeout(
            step_timeout,
            self.perform_action(&step.action, session, locators, vars),
        )
        .await;

        let (status, message) = match exec_res {
            Ok(Ok(msg)) => (RunStatus::Passed, msg),
            Ok(Err(e)) => (RunStatus::Failed, e.to_string()),
            Err(_) => (
                RunStatus::Failed,
                format!("Step timed out after {}ms", step_timeout.as_millis()),
            ),
        };

        let mut screenshot_path = None;
        let mut xml_snapshot_path = None;

        if step.screenshot_after || (status == RunStatus::Failed && screenshot_on_fail) {
            if let Ok(png_bytes) = session.screenshot_png().await {
                let rel = format!("{run_id}/{item_id}_step_{step_idx}.png");
                let abs = self.config.artifacts_dir.join(&rel);
                if tokio::fs::write(&abs, &png_bytes).await.is_ok() {
                    screenshot_path = Some(format!("/artifacts/{rel}"));
                }
            }
            if status == RunStatus::Failed
                && let Ok(xml) = session.page_source().await
            {
                let rel = format!("{run_id}/{item_id}_step_{step_idx}.xml");
                let abs = self.config.artifacts_dir.join(&rel);
                if tokio::fs::write(&abs, xml.as_bytes()).await.is_ok() {
                    xml_snapshot_path = Some(format!("/artifacts/{rel}"));
                }
            }
        }

        StepResult {
            step_id: step.id.clone(),
            step_name: step.name.clone(),
            action_type,
            status,
            duration_ms: start.elapsed().as_millis() as u64,
            message,
            screenshot_path,
            xml_snapshot_path,
        }
    }

    async fn perform_action(
        &self,
        action: &StepAction,
        session: &dyn DriverSession,
        locators: &[LocatorEntry],
        vars: &HashMap<String, String>,
    ) -> TaraResult<String> {
        match action {
            StepAction::Tap { strategy, selector } => {
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                session.click_element(&el).await?;
                Ok("Tapped element".into())
            }
            StepAction::TapCoordinates { x, y } => {
                session.tap_coordinates(*x, *y).await?;
                Ok(format!("Tapped coordinates ({x}, {y})"))
            }
            StepAction::DoubleTap { strategy, selector } => {
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                session.double_tap_element(&el).await?;
                Ok("Double tapped element".into())
            }
            StepAction::LongPress {
                strategy,
                selector,
                duration_ms,
            } => {
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                session.long_press_element(&el, *duration_ms).await?;
                Ok(format!("Long pressed for {duration_ms}ms"))
            }
            StepAction::TypeText {
                strategy,
                selector,
                text,
                clear_first,
            } => {
                let resolved_text = interpolate_template(text, vars);
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                let _ = session.click_element(&el).await;
                if *clear_first {
                    let _ = session.clear_element(&el).await;
                }
                session.send_keys(&el, &resolved_text).await?;
                Ok(format!("Typed text ({} chars)", resolved_text.len()))
            }
            StepAction::ClearText { strategy, selector } => {
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                session.clear_element(&el).await?;
                Ok("Cleared element text".into())
            }
            StepAction::Swipe {
                direction,
                percent,
                duration_ms,
            } => {
                session.swipe(direction, *percent, *duration_ms).await?;
                Ok(format!("Swiped {:?}", direction))
            }
            StepAction::ScrollToText { text } => {
                let target = interpolate_template(text, vars);
                let escaped = target.replace('"', "\\\"");
                let ui_sel_text = format!(
                    "new UiScrollable(new UiSelector().scrollable(true)).scrollIntoView(new UiSelector().textContains(\"{escaped}\"))"
                );
                if session
                    .find_element(&LocatorStrategy::AndroidUiautomator, &ui_sel_text)
                    .await
                    .is_ok()
                {
                    return Ok(format!("Scrolled to '{target}'"));
                }
                let ui_sel_desc = format!(
                    "new UiScrollable(new UiSelector().scrollable(true)).scrollIntoView(new UiSelector().descriptionContains(\"{escaped}\"))"
                );
                if session
                    .find_element(&LocatorStrategy::AndroidUiautomator, &ui_sel_desc)
                    .await
                    .is_ok()
                {
                    return Ok(format!("Scrolled to '{target}'"));
                }
                for _ in 0..5 {
                    if session
                        .find_element(
                            &LocatorStrategy::AndroidUiautomator,
                            &format!("new UiSelector().textContains(\"{escaped}\")"),
                        )
                        .await
                        .is_ok()
                        || session
                            .find_element(
                                &LocatorStrategy::AndroidUiautomator,
                                &format!("new UiSelector().descriptionContains(\"{escaped}\")"),
                            )
                            .await
                            .is_ok()
                    {
                        return Ok(format!("Scrolled to '{target}'"));
                    }
                    session
                        .swipe(&crate::models::SwipeDirection::Up, 0.55, 350)
                        .await?;
                }
                Err(TaraError::WebDriver(format!(
                    "Could not scroll to text '{target}'"
                )))
            }
            StepAction::PressKeycode { keycode } => {
                session.press_keycode(*keycode).await?;
                Ok(format!("Pressed keycode {keycode}"))
            }
            StepAction::HideKeyboard => {
                session.hide_keyboard().await?;
                Ok("Hid soft keyboard".into())
            }
            StepAction::LaunchApp { app_id } => {
                let resolved = app_id.as_deref().map(|s| interpolate_template(s, vars));
                session.launch_app(resolved.as_deref()).await?;
                Ok("Launched application".into())
            }
            StepAction::TerminateApp { app_id } => {
                let pkg = interpolate_template(app_id, vars);
                session.terminate_app(&pkg).await?;
                Ok(format!("Terminated {pkg}"))
            }
            StepAction::BackgroundApp { seconds } => {
                session.background_app(*seconds).await?;
                Ok(format!("Backgrounded app for {seconds}s"))
            }
            StepAction::SwitchContext { context_name } => {
                let target = interpolate_template(context_name, vars);
                let available = session.get_contexts().await?;
                let matched = available
                    .iter()
                    .find(|c| *c == &target || c.starts_with(&target))
                    .cloned()
                    .unwrap_or(target);
                session.switch_context(&matched).await?;
                Ok(format!("Switched context to {matched}"))
            }
            StepAction::OpenUrl { url } => {
                let resolved = interpolate_template(url, vars);
                session.open_url(&resolved).await?;
                Ok(format!("Opened URL {resolved}"))
            }
            StepAction::DeepLink { url, package_name } => {
                let resolved_url = interpolate_template(url, vars);
                let resolved_pkg = interpolate_template(package_name, vars);
                session.deep_link(&resolved_url, &resolved_pkg).await?;
                Ok(format!("Triggered deep link {resolved_url}"))
            }
            StepAction::WaitForVisible {
                strategy,
                selector,
                timeout_ms,
            } => {
                let deadline = Instant::now() + Duration::from_millis(*timeout_ms);
                loop {
                    if let Ok(el) =
                        find_with_fallback(session, locators, strategy, selector, vars).await
                        && session.is_element_displayed(&el).await.unwrap_or(true)
                    {
                        return Ok("Element became visible".into());
                    }
                    if Instant::now() >= deadline {
                        return Err(TaraError::WebDriver(format!(
                            "Timed out waiting for element to become visible: {selector}"
                        )));
                    }
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
            }
            StepAction::WaitForGone {
                strategy,
                selector,
                timeout_ms,
            } => {
                let deadline = Instant::now() + Duration::from_millis(*timeout_ms);
                loop {
                    let found =
                        find_with_fallback(session, locators, strategy, selector, vars).await;
                    if found.is_err() {
                        return Ok("Element disappeared".into());
                    }
                    if Instant::now() >= deadline {
                        return Err(TaraError::WebDriver(format!(
                            "Timed out waiting for element to disappear: {selector}"
                        )));
                    }
                    tokio::time::sleep(Duration::from_millis(250)).await;
                }
            }
            StepAction::Sleep { ms } => {
                tokio::time::sleep(Duration::from_millis((*ms).min(30_000))).await;
                Ok(format!("Slept {ms}ms"))
            }
            StepAction::TakeScreenshot { label } => {
                let _ = session.screenshot_png().await?;
                Ok(format!(
                    "Captured screenshot {}",
                    label.as_deref().unwrap_or("")
                ))
            }
            StepAction::ExecuteMobileCommand { command, args } => {
                let res = session.execute_mobile_command(command, args.clone()).await?;
                Ok(format!("Executed {command}: {res}"))
            }
            StepAction::AssertVisible { strategy, selector } => {
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                if session.is_element_displayed(&el).await? {
                    Ok("Assertion passed: element is visible".into())
                } else {
                    Err(TaraError::WebDriver(format!(
                        "Assertion failed: element '{selector}' exists but is not visible"
                    )))
                }
            }
            StepAction::AssertNotVisible { strategy, selector } => {
                match find_with_fallback(session, locators, strategy, selector, vars).await {
                    Err(_) => Ok("Assertion passed: element is not present".into()),
                    Ok(el) => {
                        if !session.is_element_displayed(&el).await.unwrap_or(false) {
                            Ok("Assertion passed: element is hidden".into())
                        } else {
                            Err(TaraError::WebDriver(format!(
                                "Assertion failed: element '{selector}' is unexpectedly visible"
                            )))
                        }
                    }
                }
            }
            StepAction::AssertTextEquals {
                strategy,
                selector,
                expected,
            } => {
                let expected_val = interpolate_template(expected, vars);
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                let mut actual = session.get_element_text(&el).await.unwrap_or_default();
                if actual.is_empty()
                    && let Ok(Some(desc)) = session.get_element_attribute(&el, "content-desc").await
                {
                    actual = desc;
                }
                if actual == expected_val {
                    Ok(format!("Assertion passed: text == '{expected_val}'"))
                } else {
                    Err(TaraError::WebDriver(format!(
                        "Assertion failed: expected '{expected_val}', got '{actual}'"
                    )))
                }
            }
            StepAction::AssertTextContains {
                strategy,
                selector,
                expected,
            } => {
                let expected_val = interpolate_template(expected, vars);
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                let mut actual = session.get_element_text(&el).await.unwrap_or_default();
                if actual.is_empty()
                    && let Ok(Some(desc)) = session.get_element_attribute(&el, "content-desc").await
                {
                    actual = desc;
                }
                if actual.contains(&expected_val) {
                    Ok(format!("Assertion passed: '{actual}' contains '{expected_val}'"))
                } else {
                    Err(TaraError::WebDriver(format!(
                        "Assertion failed: '{actual}' does not contain '{expected_val}'"
                    )))
                }
            }
            StepAction::AssertAttributeEquals {
                strategy,
                selector,
                attribute,
                expected,
            } => {
                let expected_val = interpolate_template(expected, vars);
                let el = find_with_fallback(session, locators, strategy, selector, vars).await?;
                let actual = session
                    .get_element_attribute(&el, attribute)
                    .await?
                    .unwrap_or_default();
                if actual == expected_val {
                    Ok(format!(
                        "Assertion passed: {attribute} == '{expected_val}'"
                    ))
                } else {
                    Err(TaraError::WebDriver(format!(
                        "Assertion failed for {attribute}: expected '{expected_val}', got '{actual}'"
                    )))
                }
            }
            StepAction::AssertElementCount {
                strategy,
                selector,
                expected_count,
            } => {
                let (strat, sel) = resolve_locator(locators, strategy, selector, vars)?;
                let found = session.find_elements(&strat, &sel).await?;
                if found.len() == *expected_count {
                    Ok(format!("Assertion passed: found {} element(s)", found.len()))
                } else {
                    Err(TaraError::WebDriver(format!(
                        "Assertion failed: expected {expected_count} elements, found {}",
                        found.len()
                    )))
                }
            }
            StepAction::AssertContext { expected_prefix } => {
                let prefix = interpolate_template(expected_prefix, vars);
                let actual = session.get_current_context().await?;
                if actual.starts_with(&prefix) {
                    Ok(format!("Assertion passed: active context is {actual}"))
                } else {
                    Err(TaraError::WebDriver(format!(
                        "Assertion failed: expected context starting with '{prefix}', got '{actual}'"
                    )))
                }
            }
        }
    }

    fn emit_log(
        &self,
        run_id: &str,
        case_id: &str,
        device_udid: &str,
        level: &str,
        message: &str,
    ) {
        let _ = self.tx.send(LiveEvent::RunLog {
            run_id: run_id.to_string(),
            case_id: case_id.to_string(),
            device_udid: device_udid.to_string(),
            level: level.to_string(),
            message: message.to_string(),
            timestamp: Utc::now().to_rfc3339(),
        });
    }

    pub fn artifacts_dir(&self) -> PathBuf {
        self.config.artifacts_dir.clone()
    }
}

pub fn resolve_locator(
    locators: &[LocatorEntry],
    strategy: &LocatorStrategy,
    selector: &str,
    vars: &HashMap<String, String>,
) -> TaraResult<(LocatorStrategy, String)> {
    let interpolated = interpolate_template(selector, vars);
    if *strategy == LocatorStrategy::RepoRef {
        let entry = locators
            .iter()
            .find(|l| l.name == interpolated || l.id == interpolated)
            .ok_or_else(|| {
                TaraError::NotFound(format!("Locator '{interpolated}' in repository"))
            })?;
        Ok((entry.strategy.clone(), interpolate_template(&entry.selector, vars)))
    } else {
        Ok((strategy.clone(), interpolated))
    }
}

async fn find_with_fallback(
    session: &dyn DriverSession,
    locators: &[LocatorEntry],
    strategy: &LocatorStrategy,
    selector: &str,
    vars: &HashMap<String, String>,
) -> TaraResult<String> {
    let interpolated = interpolate_template(selector, vars);
    if *strategy == LocatorStrategy::RepoRef {
        let entry = locators
            .iter()
            .find(|l| l.name == interpolated || l.id == interpolated)
            .ok_or_else(|| {
                TaraError::NotFound(format!("Locator '{interpolated}' in repository"))
            })?;
        let primary_sel = interpolate_template(&entry.selector, vars);
        if let Ok(el) = session.find_element(&entry.strategy, &primary_sel).await {
            return Ok(el);
        }
        for fb in &entry.fallback_selectors {
            let fb_sel = interpolate_template(&fb.selector, vars);
            if let Ok(el) = session.find_element(&fb.strategy, &fb_sel).await {
                return Ok(el);
            }
        }
        session.find_element(&entry.strategy, &primary_sel).await
    } else {
        session.find_element(strategy, &interpolated).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn engine_executes_seeded_suite_end_to_end_on_virtual_simulator() {
        let tmp = TempDir::new().unwrap();
        let cfg = AppConfig::from_root(tmp.path(), "127.0.0.1".into(), 0).unwrap();
        let db = Database::open(&cfg.db_path).unwrap();
        let (tx, _rx) = broadcast::channel(64);
        let engine = TestEngine::new(cfg, db.clone(), tx);

        let projects = db.list_projects().unwrap();
        let suites = db.list_suites(Some(&projects[0].id)).unwrap();
        let envs = db.list_environments(Some(&projects[0].id)).unwrap();

        let run = engine
            .run_blocking(StartRunRequest {
                project_id: projects[0].id.clone(),
                suite_id: Some(suites[0].id.clone()),
                test_case_ids: None,
                execution_profile_id: "profile-virtual-sim".into(),
                environment_id: Some(envs[0].id.clone()),
                device_udids: vec!["virtual-pixel-8".into()],
                parallel_workers: 2,
                trigger: "test".into(),
            })
            .await
            .unwrap();

        assert_eq!(run.status, RunStatus::Passed);
        assert_eq!(run.total_cases, 3);
        assert_eq!(run.passed_cases, 3);
        assert_eq!(run.failed_cases, 0);
        assert_eq!(run.items.len(), 3);
    }
}
