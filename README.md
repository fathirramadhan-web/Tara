<p align="center">
  <img src="frontend/public/tara-icon.svg" alt="TARA Icon" width="76" height="76" />
</p>

<h1 align="center">TARA — Test Android Releases Automatically</h1>

<p align="center">
  <strong>Rust-Powered Appium 2 Automation Command Center for Android Native, Hybrid, Flutter, and WebView Testing</strong>
</p>

<p align="center">
  <code>Rust Core</code> · <code>Tokio Async Engine</code> · <code>Axum REST &amp; WebSocket</code> · <code>Appium 2 W3C</code> · <code>SQLite</code> · <code>React 19 + Tailwind CSS</code>
</p>

---

**TARA** is an end-to-end web and CLI mobile test automation platform engineered in **Rust** and integrated directly with **Appium 2** (`UiAutomator2`) and **ADB**. It combines visual test authoring, live Android UI hierarchy inspection with ranked locator generation, emulator/device lifecycle orchestration, a built-in Virtual Android Simulator for instant offline verification, and parallel test execution with **HTML**, **JUnit XML**, and **Allure JSON** reporting.

## Key Capabilities

- **Zero-External-DB Rust Core & Native W3C WebDriver Client**: High-concurrency `tokio` execution engine paired with an `axum` REST/WebSocket server, embedded `rusqlite` persistence, and a native `reqwest`-based Appium 2 W3C Actions client.
- **Visual Test Case Builder & Data-Driven Execution**: Manage multi-project workspaces, test suites, step sequences (gestures, text input, context switches, deep links, explicit waits, and assertions), `{{variable}}` environment interpolation, dataset-driven rows, shared Locator Repositories with fallback selectors, YAML import/export, and multi-language code generation (`WebdriverIO TypeScript`, `Appium Python`, `Rust TARA`).
- **Live Element Inspector & Interactive Mirroring**: Attach to an active screen (`attach_only`) or launch a target app session, render interactive SVG bounding-box overlays over live screenshots, search Android XML / WebView trees parsed by `roxmltree`, evaluate ranked locator candidates (`accessibility_id`, `id`, `android_uiautomator`, `xpath`), test locators live, and record steps directly into test cases.
- **Devices, APK Vault & Appium 2 Manager**: Auto-discover ADB devices, auto-connect MuMu Android emulator ports, upload and install `.apk` builds, stream live `adb logcat`, and start/stop/probe local Appium 2 servers directly from the browser.
- **Built-in Virtual Android Simulator**: Inspect Native/WebView hierarchies and execute complete test suites offline before connecting a physical device or cloud grid.
- **Real-Time Telemetry & Exportable Reports**: Monitor live step logs over `/ws/events`, capture failure screenshots and XML hierarchy snapshots automatically, visualize pass/fail trends on the Command Center Dashboard, and export **Standalone HTML**, **JUnit XML**, and **Allure JSON** reports via UI, REST API, or headless CI/CD CLI (`tara run`).

---

## System Architecture

```mermaid
flowchart TB
    subgraph Clients["User Interfaces & CI/CD"]
        WebUI["React 19 Command Center (Vite + Tailwind)"]
        CLI["Headless CLI Runner (tara serve / run / doctor)"]
    end

    subgraph RustCore["Rust Platform Core (src/)"]
        API["Axum HTTP Router & WebSocket Hub (api/mod.rs)"]
        Engine["Tokio Parallel Execution Engine (engine/mod.rs)"]
        W3C["Native W3C WebDriver Client (appium/client.rs)"]
        Caps["Capabilities & Variable Interpolator (appium/capabilities.rs)"]
        Sim["Virtual Android Simulator (appium/simulator.rs)"]
        Inspector["roxmltree XML Parser & Locator Ranker (inspector/mod.rs)"]
        Reporter["HTML / JUnit XML / Allure Exporter (reports/mod.rs)"]
        DB[("Bundled SQLite DB & Artifact Store (db/mod.rs)")]
    end

    subgraph Tooling["Host Process & Device Managers (managers/)"]
        ADB["ADB & MuMu Auto-Connect (adb.rs)"]
        AppiumMgr["Appium 2 Process Manager (appium_server.rs)"]
        Doctor["Environment Doctor (doctor.rs)"]
    end

    subgraph Targets["Target Android Environments"]
        RealADB["Physical Devices & MuMu Emulator (127.0.0.1:16384)"]
        Appium2["Local Appium 2 Server (UiAutomator2 :4723)"]
        CloudGrid["Cloud Grids (BrowserStack / Sauce Labs / LambdaTest)"]
        VirtualDev["Virtual Devices (virtual-pixel-8 / virtual-galaxy-s24)"]
    end

    WebUI <-->|"HTTP JSON & /ws/events"| API
    CLI --> Engine
    CLI --> Doctor
    API --> Engine
    API --> Inspector
    API --> ADB
    API --> AppiumMgr
    API --> Reporter
    API --> DB
    Engine --> Caps
    Engine --> W3C
    Engine --> Sim
    Engine --> DB
    W3C --> Appium2
    W3C --> CloudGrid
    Appium2 --> RealADB
    ADB --> RealADB
    Sim --> VirtualDev
```

---

## User Flow & End-to-End Automation Lifecycle

```mermaid
flowchart LR
    S1["1. Verify Toolchain (Doctor & CI/CD)"] --> S2["2. Connect Device & Boot Appium (Devices & Appium)"]
    S2 --> S3["3. Inspect Screens & Rank Locators (Element Inspector)"]
    S3 --> S4["4. Build Steps or Import YAML (Test Builder)"]
    S4 --> S5["5. Launch Parallel Run (Dashboard / Runs)"]
    S5 --> S6["6. Stream Live Logs & Export Reports (HTML / JUnit / Allure)"]
```

1. **Toolchain Verification (`Doctor & CI/CD`)**: Run `tara doctor` or open **Doctor & CI/CD** to verify Node.js, Java JDK, `ANDROID_HOME`, `adb`, Appium 2 CLI, `UiAutomator2`, and the built-in Virtual Simulator. Override paths persistently via **Toolchain Overrides** when binaries reside outside system `PATH`.
2. **Device Discovery, APK Deployment & Appium Server (`Devices & Appium`)**: Click **Scan ADB** or **Auto-Connect MuMu**, upload target `.apk` artifacts into the **APK Artifact Vault**, install packages onto devices, stream live `adb logcat`, and start local Appium 2 instances with `--relaxed-security` and CORS enabled.
3. **UI Discovery & Smart Locators (`Element Inspector`)**: Start a live inspector session (optionally checking **Attach Current Screen** to inspect already-open Flutter or Android screens without restarting the app). Click elements on the screen mirror or XML tree to inspect ranked locators (`accessibility_id`, `id`, `android_uiautomator`, `xpath`), validate matches with **Test Locator Live**, trigger live taps/swipes/text input, or save steps and locators directly into the active project.
4. **Suite Authoring & YAML Workflows (`Test Builder`)**: Configure project `app_package` and `app_activity`, organize suites and cases, bind shared repository locators (`repo_ref`), add CSV/JSON data-driven rows, import or export declarative YAML suites (`samples/*.yaml`), and generate starter scripts for external frameworks.
5. **Parallel Execution & Live Telemetry (`Dashboard` & `Runs & Reports`)**: Select a target workspace and device right inside the Dashboard **Quick Launch Console**, or fan out executions across multiple devices via **Runs & Reports** (`parallel_workers`). Track live execution trends on the Dashboard, inspect step-by-step pass/fail timelines alongside failure PNG/XML captures, and download HTML, JUnit XML, or Allure JSON reports.

---

## Interface & Feature Showcase

### 1. Command Center Dashboard
Monitor pass-rate radial gauges, average execution latency sparklines, stacked pass/fail run history, live device fleet connectivity, toolchain readiness, flaky test watches, and launch target runs directly from the **Quick Launch Console**.

![TARA Command Center Dashboard](docs/screenshots/dashboard.png)

### 2. Visual Test Builder & YAML Suites
Author ordered step sequences with explicit strategies (`accessibility_id`, `xpath`, `id`, `android_uiautomator`, `repo_ref`), configure retries, manage environment variables and datasets, and import/export YAML suites.

![TARA Visual Test Builder](docs/screenshots/test-builder.png)

### 3. Live Element Inspector
Inspect Native and Hybrid WebView hierarchies side-by-side with interactive SVG bounding boxes, view ranked locator confidence scores, live-test XPath/Accessibility selectors, and record user interactions directly into steps.

![TARA Live Element Inspector](docs/screenshots/element-inspector.png)

### 4. Devices, APK Vault & Appium 2 Manager
Scan physical and emulator ADB connections (including MuMu auto-connect), manage uploaded `.apk` artifacts, stream `adb logcat`, and supervise Appium 2 server processes with live console logs.

![TARA Devices & Appium Manager](docs/screenshots/devices-appium.png)

### 5. Parallel Runs & Exportable Reports
Inspect historical and active runs (`PASSED`, `PARTIAL`, `FAILED`), drill into step-by-step timings and failure snapshots, and export standalone HTML, JUnit XML, or Allure JSON reports in one click.

![TARA Runs & Reports](docs/screenshots/runs-reports.png)

### 6. Environment Doctor & CI/CD Generator
Inspect host SDK/Appium readiness, configure custom executable overrides, manage execution profiles (Local Appium, BrowserStack, Sauce Labs, LambdaTest, Remote Grids), and generate ready-to-use GitHub Actions / GitLab CI pipelines.

![TARA Doctor & CI/CD](docs/screenshots/doctor-cicd.png)

---

## Sample Project Case Study: Moneyku E2E QA & Report

To validate TARA against a real-world production-style Flutter + Rust FFI Android application (**Moneyku**, `app.moneyku.moneyku/.MainActivity`), this repository includes a complete end-to-end sample suite and QA execution report executed on **MuMu Player Android 15 (API 35, `SM_A156E`, `1080x1920`, ADB `127.0.0.1:16384`)** via **Appium `4.0.2`**:

- **Automated Regression YAML Suite**: [`samples/moneyku_e2e_suite.yaml`](samples/moneyku_e2e_suite.yaml)
  - Covers cold-start baseline balance & security checks (`E2E-01-R`), calculator zero-guard + numpad expression evaluation & `/profile` XP verification (`E2E-02-R`), wallet balance reconciliation & BI-FAST transfer simulator (`E2E-03-R`), multi-tab Reports & Moku AI assistant (`E2E-04-09-R`), multi-workspace data isolation across Personal / Couple / Bisnis (`E2E-10-R`), and demo state teardown (`E2E-11-R`).
- **Full Audit & Execution Report**: [`docs/MONEYKU_E2E_TEST_REPORT.md`](docs/MONEYKU_E2E_TEST_REPORT.md)
  - Documents specification repairs against the original 22-page `Moneyku_test.pdf` (UI label mismatches, global month state coupling, `Patungan` initial state differences, and Flutter Accessibility/`content-desc` behavior).
  - Adds **6 boundary/edge-case scenarios** (`E2E-12.9`–`E2E-12.14`: short PIN validation, over-balance spending, debt overpayment clamping, zero-item bill splits, zero-tenor loans, and Android background/resume lifecycle).
  - Records **TARA Run `5d2ef83e-e304-4c9f-ab51-96b0306debce` (`6 / 6 PASSED`, `41.460s`, `0` JUnit failures)** alongside **16 prioritized defect findings (P0–P3)** including a cross-workspace No-Spend validation leak (P0), multi-item bill-split aggregation mismatch (P0), and calculator division-by-zero parser flaw (P0).

You can import [`samples/moneyku_e2e_suite.yaml`](samples/moneyku_e2e_suite.yaml) or [`samples/smoke_suite.yaml`](samples/smoke_suite.yaml) directly in **Test Builder -> Import YAML** or via REST API:

```bash
curl -X POST http://127.0.0.1:8080/api/projects/<PROJECT_ID>/import/yaml -H "Content-Type: application/json" -d "{\"yaml\": \"...\"}"
```

---

## Project Structure

```text
f:/QA
├── Cargo.toml
├── Cargo.lock
├── README.md
├── docs/
│   ├── MONEYKU_E2E_TEST_REPORT.md
│   └── screenshots/
│       ├── dashboard.png
│       ├── devices-appium.png
│       ├── doctor-cicd.png
│       ├── element-inspector.png
│       ├── runs-reports.png
│       └── test-builder.png
├── samples/
│   ├── moneyku_e2e_suite.yaml
│   └── smoke_suite.yaml
├── src/
│   ├── config.rs
│   ├── error.rs
│   ├── lib.rs
│   ├── main.rs
│   ├── api/mod.rs
│   ├── appium/
│   │   ├── capabilities.rs
│   │   ├── client.rs
│   │   ├── mod.rs
│   │   └── simulator.rs
│   ├── db/mod.rs
│   ├── engine/mod.rs
│   ├── inspector/mod.rs
│   ├── managers/
│   │   ├── adb.rs
│   │   ├── appium_server.rs
│   │   ├── doctor.rs
│   │   └── mod.rs
│   ├── models/mod.rs
│   └── reports/mod.rs
├── tests/
│   └── integration_tests.rs
└── frontend/
    ├── index.html
    ├── package.json
    ├── vite.config.ts
    ├── public/
    │   └── tara-icon.svg
    └── src/
        ├── App.tsx
        ├── api.ts
        ├── index.css
        ├── main.tsx
        ├── types.ts
        ├── components/
        │   └── TaraLogo.tsx
        └── pages/
            ├── DashboardPage.tsx
            ├── DevicesPage.tsx
            ├── InspectorPage.tsx
            ├── RunsPage.tsx
            ├── SettingsPage.tsx
            └── TestBuilderPage.tsx
```

---

## Quick Start

### Prerequisites
- **Rust** toolchain (`cargo` / `rustc`)
- **Node.js** & **npm** (to compile the React frontend bundle)
- *(Optional for live Android testing)* **Android SDK (`adb`)**, **Java JDK**, and **Appium 2** with the **UiAutomator2** driver:

```bash
npm install -g appium
appium driver install uiautomator2
```

### 1. Build the Frontend Bundle

```bash
cd frontend
npm install
npm run build
cd ..
```

### 2. Verify Host Toolchain

```bash
cargo run -- doctor
```

### 3. Start the TARA Web Platform

```bash
cargo run -- serve --host 127.0.0.1 --port 8080
```

Open `http://127.0.0.1:8080` in your browser.

### 4. Run Tests Headlessly (CI/CD CLI)

```bash
cargo run -- run --profile profile-virtual-sim --parallel 2 --junit reports/junit.xml --html reports/report.html --allure reports/allure.json
```

`tara run` returns exit code `0` when all cases pass (`RunStatus::Passed`) and exits non-zero (`1`) otherwise, making it suitable for GitHub Actions, GitLab CI, and Jenkins gates.

---

## REST & WebSocket API Overview

| Domain | Endpoints |
| :--- | :--- |
| **System & Diagnostics** | `GET /api/health`, `GET /api/doctor`, `GET /api/analytics`, `GET / POST /api/settings` |
| **Test Assets** | `GET / POST /api/projects`, `PUT / DELETE /api/projects/{id}`, `GET / POST /api/suites`, `DELETE /api/suites/{id}`, `GET /api/suites/{id}/export/yaml`, `POST /api/projects/{id}/import/yaml` |
| **Cases, Locators & Envs** | `CRUD /api/test-cases`, `GET /api/test-cases/{id}/codegen`, `CRUD /api/locators`, `CRUD /api/environments`, `CRUD /api/execution-profiles` |
| **Devices & Appium 2** | `GET /api/devices`, `POST /api/devices/connect`, `POST /api/devices/{udid}/disconnect`, `POST /api/devices/{udid}/install-apk`, `POST /api/devices/{udid}/uninstall`, `GET / POST /api/devices/{udid}/logcat*`, `GET / POST /api/apks`, `GET / POST /api/appium-servers*` |
| **Live Inspector** | `POST /api/inspector/session`, `DELETE /api/inspector/session/{id}`, `GET /api/inspector/session/{id}/snapshot`, `POST /api/inspector/session/{id}/action`, `POST /api/inspector/session/{id}/test-locator` |
| **Runs, Reports & Live Stream** | `GET / POST /api/runs`, `GET /api/runs/{id}`, `POST /api/runs/{id}/abort`, `GET /api/runs/{id}/export/{html,junit,allure}`, `GET /api/cicd/template`, `WS /ws/events` |

---

## Running Platform Tests

```bash
cargo test
```

Runs Rust unit tests (`src/lib.rs`) covering W3C capabilities, XML/locator ranking, SQLite CRUD, API routes, mock Appium HTTP session execution, virtual simulator runs, and integration tests (`tests/integration_tests.rs`).
