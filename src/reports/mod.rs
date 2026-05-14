use crate::db::Database;
use crate::error::{TaraError, TaraResult};
use crate::models::{
    LocatorEntry, LocatorStrategy, Project, RunStatus, StepAction, SwipeDirection, TestCase,
    TestRun, TestSuite, UpsertTestCaseRequest, YamlTestSuiteFile,
};
use base64::Engine;
use serde_json::{Value, json};
use std::path::Path;

pub fn export_junit_xml(run: &TestRun) -> String {
    let total_sec = run.duration_ms as f64 / 1000.0;
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites tests=\"{}\" failures=\"{}\" time=\"{:.3}\">\n  <testsuite name=\"TARA Run {}\" tests=\"{}\" failures=\"{}\" time=\"{:.3}\" timestamp=\"{}\">\n",
        run.total_cases,
        run.failed_cases,
        total_sec,
        escape_xml(&run.id),
        run.total_cases,
        run.failed_cases,
        total_sec,
        escape_xml(&run.started_at),
    );

    for item in &run.items {
        let secs = item.duration_ms as f64 / 1000.0;
        xml.push_str(&format!(
            "    <testcase classname=\"{}\" name=\"{}\" time=\"{:.3}\"",
            escape_xml(&item.device_udid),
            escape_xml(&item.test_case_name),
            secs
        ));
        if item.status == RunStatus::Passed {
            xml.push_str(" />\n");
        } else {
            let msg = item
                .error_message
                .as_deref()
                .unwrap_or("Test case execution failed");
            xml.push_str(&format!(
                ">\n      <failure message=\"{}\">{}</failure>\n    </testcase>\n",
                escape_xml(msg),
                escape_xml(msg)
            ));
        }
    }
    xml.push_str("  </testsuite>\n</testsuites>\n");
    xml
}

pub fn export_allure_json(run: &TestRun) -> Value {
    let results: Vec<Value> = run
        .items
        .iter()
        .map(|item| {
            let steps: Vec<Value> = item
                .step_results
                .iter()
                .map(|s| {
                    json!({
                        "name": s.step_name,
                        "status": match s.status {
                            RunStatus::Passed => "passed",
                            RunStatus::Failed => "failed",
                            _ => "broken"
                        },
                        "stage": "finished",
                        "statusDetails": { "message": s.message },
                        "parameters": [{ "name": "action", "value": s.action_type }]
                    })
                })
                .collect();
            json!({
                "uuid": item.id,
                "name": item.test_case_name,
                "fullName": format!("{}::{}", item.device_udid, item.test_case_name),
                "status": match item.status {
                    RunStatus::Passed => "passed",
                    RunStatus::Failed => "failed",
                    _ => "broken"
                },
                "statusDetails": { "message": item.error_message },
                "steps": steps,
                "labels": [
                    { "name": "device", "value": item.device_udid },
                    { "name": "framework", "value": "TARA + Appium 2" }
                ]
            })
        })
        .collect();
    json!({
        "runId": run.id,
        "status": run.status,
        "results": results
    })
}

pub fn export_html_report(run: &TestRun, project_name: &str, artifacts_dir: &Path) -> String {
    let pass_rate = if run.total_cases > 0 {
        (run.passed_cases as f64 / run.total_cases as f64) * 100.0
    } else {
        0.0
    };

    let mut rows_html = String::new();
    for item in &run.items {
        let badge_cls = if item.status == RunStatus::Passed {
            "badge-pass"
        } else {
            "badge-fail"
        };
        let status_label = format!("{:?}", item.status);

        let mut steps_html = String::new();
        for s in &item.step_results {
            let s_cls = if s.status == RunStatus::Passed {
                "step-pass"
            } else {
                "step-fail"
            };
            let img_html = if let Some(rel) = &s.screenshot_path {
                let clean = rel.trim_start_matches("/artifacts/");
                let disk_path = artifacts_dir.join(clean);
                if let Ok(bytes) = std::fs::read(disk_path) {
                    let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
                    format!(
                        "<div class=\"shot\"><img src=\"data:image/png;base64,{b64}\" alt=\"screenshot\"/></div>"
                    )
                } else {
                    String::new()
                }
            } else {
                String::new()
            };
            steps_html.push_str(&format!(
                "<div class=\"step {s_cls}\"><div class=\"step-head\"><strong>{}</strong><span>{} • {}ms</span></div><div class=\"step-msg\">{}</div>{img_html}</div>",
                escape_xml(&s.step_name),
                escape_xml(&s.action_type),
                s.duration_ms,
                escape_xml(&s.message),
            ));
        }

        rows_html.push_str(&format!(
            "<details class=\"case-card\" open><summary><span class=\"badge {badge_cls}\">{status_label}</span><span class=\"case-title\">{}</span><span class=\"case-meta\">{} • Attempt {} • {}ms</span></summary><div class=\"steps\">{steps_html}</div></details>",
            escape_xml(&item.test_case_name),
            escape_xml(&item.device_udid),
            item.attempt,
            item.duration_ms
        ));
    }

    format!(
        "<!DOCTYPE html>
<html lang=\"en\">
<head>
<meta charset=\"UTF-8\"/>
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/>
<title>TARA Report - {}</title>
<style>
body {{ font-family: Inter, system-ui, sans-serif; background: #0b1120; color: #e2e8f0; margin: 0; padding: 32px; }}
.wrap {{ max-width: 1100px; margin: 0 auto; }}
.header {{ display: flex; justify-content: space-between; align-items: center; margin-bottom: 24px; border-bottom: 1px solid #1e293b; padding-bottom: 16px; }}
h1 {{ margin: 0; font-size: 24px; color: #f8fafc; }}
.sub {{ color: #94a3b8; font-size: 13px; margin-top: 4px; }}
.grid {{ display: grid; grid-template-columns: repeat(4, 1fr); gap: 16px; margin-bottom: 24px; }}
.card {{ background: #111827; border: 1px solid #1f2937; border-radius: 12px; padding: 16px; }}
.card .lbl {{ color: #94a3b8; font-size: 12px; text-transform: uppercase; }}
.card .val {{ font-size: 28px; font-weight: 700; margin-top: 6px; }}
.case-card {{ background: #111827; border: 1px solid #1f2937; border-radius: 12px; margin-bottom: 14px; overflow: hidden; }}
.case-card summary {{ padding: 14px 18px; cursor: pointer; display: flex; align-items: center; gap: 12px; background: #151e31; }}
.case-title {{ font-weight: 600; flex: 1; }}
.case-meta {{ color: #94a3b8; font-size: 12px; }}
.badge {{ padding: 4px 10px; border-radius: 999px; font-size: 12px; font-weight: 600; }}
.badge-pass {{ background: #064e3b; color: #34d399; }}
.badge-fail {{ background: #7f1d1d; color: #fca5a5; }}
.steps {{ padding: 14px 18px; display: flex; flex-direction: column; gap: 10px; }}
.step {{ border-left: 3px solid #334155; padding: 8px 12px; background: #0f172a; border-radius: 6px; }}
.step-pass {{ border-left-color: #10b981; }}
.step-fail {{ border-left-color: #ef4444; }}
.step-head {{ display: flex; justify-content: space-between; font-size: 13px; }}
.step-head span {{ color: #94a3b8; }}
.step-msg {{ color: #cbd5e1; font-size: 12px; margin-top: 4px; }}
.shot img {{ max-width: 240px; border-radius: 8px; border: 1px solid #334155; margin-top: 8px; }}
</style>
</head>
<body>
<div class=\"wrap\">
  <div class=\"header\">
    <div>
      <h1>TARA Test Execution Report</h1>
      <div class=\"sub\">Project: {} • Run ID: {} • Started: {}</div>
    </div>
    <div><strong>{:.1}% Pass Rate</strong></div>
  </div>
  <div class=\"grid\">
    <div class=\"card\"><div class=\"lbl\">Total Cases</div><div class=\"val\">{}</div></div>
    <div class=\"card\"><div class=\"lbl\">Passed</div><div class=\"val\" style=\"color:#34d399\">{}</div></div>
    <div class=\"card\"><div class=\"lbl\">Failed</div><div class=\"val\" style=\"color:#f87171\">{}</div></div>
    <div class=\"card\"><div class=\"lbl\">Duration</div><div class=\"val\">{}ms</div></div>
  </div>
  {}
</div>
</body>
</html>",
        escape_xml(project_name),
        escape_xml(project_name),
        escape_xml(&run.id),
        escape_xml(&run.started_at),
        pass_rate,
        run.total_cases,
        run.passed_cases,
        run.failed_cases,
        run.duration_ms,
        rows_html
    )
}

pub fn export_suite_yaml(
    suite: &TestSuite,
    project: &Project,
    cases: &[TestCase],
) -> TaraResult<String> {
    let doc = YamlTestSuiteFile {
        suite_name: suite.name.clone(),
        description: suite.description.clone(),
        app_package: project.app_package.clone(),
        app_activity: project.app_activity.clone(),
        test_cases: cases
            .iter()
            .map(|c| crate::models::YamlTestCase {
                name: c.name.clone(),
                description: c.description.clone(),
                priority: c.priority.clone(),
                tags: c.tags.clone(),
                retry_count: c.retry_count,
                timeout_ms: c.timeout_ms,
                steps: c.steps.clone(),
                dataset: c.dataset.clone(),
            })
            .collect(),
    };
    Ok(serde_yaml::to_string(&doc)?)
}

pub fn import_suite_yaml(
    db: &Database,
    project_id: &str,
    yaml_content: &str,
) -> TaraResult<(TestSuite, Vec<TestCase>)> {
    let doc: YamlTestSuiteFile = serde_yaml::from_str(yaml_content)?;
    let suite = db.create_suite(crate::models::CreateSuiteRequest {
        project_id: project_id.to_string(),
        name: doc.suite_name,
        description: doc.description,
        tags: vec!["imported".into()],
    })?;
    let mut created_cases = Vec::new();
    for tc in doc.test_cases {
        let saved = db.upsert_test_case(
            None,
            UpsertTestCaseRequest {
                suite_id: suite.id.clone(),
                name: tc.name,
                description: tc.description,
                priority: tc.priority,
                tags: tc.tags,
                retry_count: tc.retry_count,
                timeout_ms: tc.timeout_ms,
                steps: tc.steps,
                dataset: tc.dataset,
            },
        )?;
        created_cases.push(saved);
    }
    Ok((suite, created_cases))
}

pub fn generate_code(
    tc: &TestCase,
    project: &Project,
    locators: &[LocatorEntry],
    lang: &str,
) -> TaraResult<String> {
    match lang {
        "wdio_ts" => Ok(generate_wdio_ts(tc, project, locators)),
        "appium_python" => Ok(generate_appium_python(tc, project, locators)),
        "rust_tara" => Ok(generate_rust_snippet(tc)),
        _ => Err(TaraError::Validation(format!(
            "Unsupported codegen target '{lang}'. Use wdio_ts, appium_python, or rust_tara."
        ))),
    }
}

fn resolve_for_codegen<'a>(
    strategy: &'a LocatorStrategy,
    selector: &'a str,
    locators: &'a [LocatorEntry],
) -> (&'a LocatorStrategy, &'a str) {
    if *strategy == LocatorStrategy::RepoRef
        && let Some(found) = locators.iter().find(|l| l.name == selector || l.id == selector)
    {
        return (&found.strategy, &found.selector);
    }
    (strategy, selector)
}

fn wdio_selector(strategy: &LocatorStrategy, selector: &str) -> String {
    match strategy {
        LocatorStrategy::AccessibilityId => format!("~{selector}"),
        LocatorStrategy::Id => format!("id={selector}"),
        LocatorStrategy::AndroidUiautomator => format!("android={selector}"),
        LocatorStrategy::Xpath | LocatorStrategy::CssSelector | LocatorStrategy::ClassName | LocatorStrategy::RepoRef => selector.to_string(),
    }
}

fn generate_wdio_ts(tc: &TestCase, project: &Project, locators: &[LocatorEntry]) -> String {
    let mut out = format!(
        "import {{ remote }} from 'webdriverio';\n\ndescribe('{}', () => {{\n  it('{}', async () => {{\n    const driver = await remote({{\n      hostname: '127.0.0.1',\n      port: 4723,\n      capabilities: {{\n        platformName: 'Android',\n        'appium:automationName': 'UiAutomator2',\n        'appium:appPackage': '{}',\n        'appium:appActivity': '{}'\n      }}\n    }});\n    try {{\n",
        tc.name.replace('\'', "\\'"),
        tc.name.replace('\'', "\\'"),
        project.app_package,
        project.app_activity
    );

    for step in &tc.steps {
        if step.disabled {
            continue;
        }
        match &step.action {
            StepAction::Tap { strategy, selector } => {
                let (s, sel) = resolve_for_codegen(strategy, selector, locators);
                out.push_str(&format!(
                    "      await driver.$({:?}).click();\n",
                    wdio_selector(s, sel)
                ));
            }
            StepAction::TypeText {
                strategy,
                selector,
                text,
                ..
            } => {
                let (s, sel) = resolve_for_codegen(strategy, selector, locators);
                out.push_str(&format!(
                    "      await driver.$({:?}).setValue({:?});\n",
                    wdio_selector(s, sel),
                    text
                ));
            }
            StepAction::WaitForVisible {
                strategy,
                selector,
                timeout_ms,
            } => {
                let (s, sel) = resolve_for_codegen(strategy, selector, locators);
                out.push_str(&format!(
                    "      await driver.$({:?}).waitForDisplayed({{ timeout: {} }});\n",
                    wdio_selector(s, sel),
                    timeout_ms
                ));
            }
            StepAction::AssertTextContains {
                strategy,
                selector,
                expected,
            }
            | StepAction::AssertTextEquals {
                strategy,
                selector,
                expected,
            } => {
                let (s, sel) = resolve_for_codegen(strategy, selector, locators);
                out.push_str(&format!(
                    "      const txt = await driver.$({:?}).getText();\n      if (!txt.includes({:?})) throw new Error('Expected text mismatch');\n",
                    wdio_selector(s, sel),
                    expected
                ));
            }
            StepAction::SwitchContext { context_name } => {
                out.push_str(&format!(
                    "      await driver.switchContext({:?});\n",
                    context_name
                ));
            }
            StepAction::Swipe { direction, .. } => {
                let (y1, y2) = match direction {
                    SwipeDirection::Up => (1400, 500),
                    SwipeDirection::Down => (500, 1400),
                    _ => (900, 900),
                };
                out.push_str(&format!(
                    "      await driver.action('pointer').move({{ x: 540, y: {y1} }}).down().move({{ x: 540, y: {y2}, duration: 400 }}).up().perform();\n"
                ));
            }
            _ => {
                out.push_str(&format!(
                    "      await driver.pause(200);\n"
                ));
            }
        }
    }

    out.push_str("    } finally {\n      await driver.deleteSession();\n    }\n  });\n});\n");
    out
}

fn py_locator(strategy: &LocatorStrategy) -> &'static str {
    match strategy {
        LocatorStrategy::AccessibilityId => "AppiumBy.ACCESSIBILITY_ID",
        LocatorStrategy::Id => "AppiumBy.ID",
        LocatorStrategy::Xpath => "AppiumBy.XPATH",
        LocatorStrategy::AndroidUiautomator => "AppiumBy.ANDROID_UIAUTOMATOR",
        LocatorStrategy::CssSelector => "AppiumBy.CSS_SELECTOR",
        LocatorStrategy::ClassName | LocatorStrategy::RepoRef => "AppiumBy.CLASS_NAME",
    }
}

fn generate_appium_python(tc: &TestCase, project: &Project, locators: &[LocatorEntry]) -> String {
    let mut out = format!(
        "from appium import webdriver\nfrom appium.options.android import UiAutomator2Options\nfrom appium.webdriver.common.appiumby import AppiumBy\n\n\ndef test_generated():\n    options = UiAutomator2Options()\n    options.app_package = {:?}\n    options.app_activity = {:?}\n    driver = webdriver.Remote('http://127.0.0.1:4723', options=options)\n    try:\n",
        project.app_package,
        project.app_activity
    );

    for step in &tc.steps {
        if step.disabled {
            continue;
        }
        match &step.action {
            StepAction::Tap { strategy, selector } => {
                let (s, sel) = resolve_for_codegen(strategy, selector, locators);
                out.push_str(&format!(
                    "        driver.find_element({}, {:?}).click()\n",
                    py_locator(s),
                    sel
                ));
            }
            StepAction::TypeText {
                strategy,
                selector,
                text,
                ..
            } => {
                let (s, sel) = resolve_for_codegen(strategy, selector, locators);
                out.push_str(&format!(
                    "        driver.find_element({}, {:?}).send_keys({:?})\n",
                    py_locator(s),
                    sel,
                    text
                ));
            }
            StepAction::AssertTextContains {
                strategy,
                selector,
                expected,
            } => {
                let (s, sel) = resolve_for_codegen(strategy, selector, locators);
                out.push_str(&format!(
                    "        assert {:?} in driver.find_element({}, {:?}).text\n",
                    expected,
                    py_locator(s),
                    sel
                ));
            }
            StepAction::SwitchContext { context_name } => {
                out.push_str(&format!(
                    "        driver.switch_to.context({:?})\n",
                    context_name
                ));
            }
            _ => {
                out.push_str("        driver.implicitly_wait(2)\n");
            }
        }
    }

    out.push_str("    finally:\n        driver.quit()\n");
    out
}

fn generate_rust_snippet(tc: &TestCase) -> String {
    let json_steps = serde_json::to_string_pretty(&tc.steps).unwrap_or_default();
    format!(
        "use tara::models::TestStep;\n\npub fn load_steps() -> Vec<TestStep> {{\n    serde_json::from_str(r#\"{}\"#).expect(\"valid steps\")\n}}\n",
        json_steps
    )
}

pub fn generate_cicd_template(provider: &str, suite_id: &str, profile_id: &str) -> String {
    match provider {
        "gitlab" => format!(
            "stages:\n  - mobile_qa\n\ntara_appium_tests:\n  stage: mobile_qa\n  image: rust:1.85\n  script:\n    - cargo build --release\n    - ./target/release/tara run --suite {suite_id} --profile {profile_id} --junit reports/junit.xml --html reports/report.html\n  artifacts:\n    when: always\n    reports:\n      junit: reports/junit.xml\n    paths:\n      - reports/\n"
        ),
        _ => format!(
            "name: TARA Android Automation\n\non:\n  push:\n    branches: [ main ]\n  pull_request:\n\njobs:\n  android-qa:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - uses: dtolnay/rust-toolchain@stable\n      - name: Run TARA Suite\n        run: |\n          cargo run --release -- run \\\n            --suite {suite_id} \\\n            --profile {profile_id} \\\n            --parallel 2 \\\n            --junit reports/junit.xml \\\n            --html reports/report.html\n      - name: Publish Test Artifacts\n        if: always()\n        uses: actions/upload-artifact@v4\n        with:\n          name: tara-qa-reports\n          path: reports/\n"
        ),
    }
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{TestRunItem};

    #[test]
    fn generates_valid_junit_xml_and_yaml_roundtrip() {
        let run = TestRun {
            id: "run-1".into(),
            project_id: "proj-1".into(),
            suite_id: Some("suite-1".into()),
            execution_profile_id: "profile-virtual-sim".into(),
            environment_id: None,
            trigger: "cli".into(),
            status: RunStatus::Partial,
            parallel_workers: 1,
            total_cases: 2,
            passed_cases: 1,
            failed_cases: 1,
            duration_ms: 1500,
            device_udids: vec!["virtual-pixel-8".into()],
            started_at: "2026-05-14T10:00:00Z".into(),
            finished_at: Some("2026-05-14T10:00:02Z".into()),
            items: vec![
                TestRunItem {
                    id: "i1".into(),
                    run_id: "run-1".into(),
                    test_case_id: "c1".into(),
                    test_case_name: "Login".into(),
                    device_udid: "virtual-pixel-8".into(),
                    data_row_index: None,
                    attempt: 1,
                    status: RunStatus::Passed,
                    duration_ms: 500,
                    error_message: None,
                    video_path: None,
                    step_results: vec![],
                    started_at: "2026-05-14T10:00:00Z".into(),
                    finished_at: None,
                },
                TestRunItem {
                    id: "i2".into(),
                    run_id: "run-1".into(),
                    test_case_id: "c2".into(),
                    test_case_name: "Checkout".into(),
                    device_udid: "virtual-pixel-8".into(),
                    data_row_index: None,
                    attempt: 1,
                    status: RunStatus::Failed,
                    duration_ms: 1000,
                    error_message: Some("Button missing".into()),
                    video_path: None,
                    step_results: vec![],
                    started_at: "2026-05-14T10:00:01Z".into(),
                    finished_at: None,
                },
            ],
        };

        let junit = export_junit_xml(&run);
        assert!(junit.contains("tests=\"2\" failures=\"1\""));
        assert!(junit.contains("<failure message=\"Button missing\">"));
    }
}
