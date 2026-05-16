# TARA — Test Android Releases Automatically

**TARA** is a full-featured, Rust-powered Web & CLI mobile automation testing platform integrated with **Appium 2** (`UiAutomator2`) for Android Native, Hybrid, and WebView applications.

## Features

- **Rust Core & Native W3C WebDriver Client**: Async Tokio execution engine, native Appium 2 HTTP/W3C Actions protocol client, SQLite persistence, and zero-external-database setup.
- **Visual Test Case Builder**: Organize Projects, Suites, and Test Cases with 27+ Android Native & WebView actions, shared Locator Repository with fallback selectors, environment variables, data-driven datasets, YAML import/export, and Code Generator (WebdriverIO TypeScript, Appium Python, Rust).
- **Live Element Inspector & Screen Mirroring**: Interactive SVG bounding-box overlay over live device/simulator screenshots, searchable Android XML / WebView DOM tree, ranked locator recommendations, live locator testing, and action recording directly into test cases.
- **Device, APK & Appium Server Manager**: Auto-discover ADB devices/emulators, manage `.apk` uploads & installs, start/stop local Appium 2 servers with live WebSocket log streaming, and stream `adb logcat`.
- **Parallel Execution & Rich Reporting**: Run tests concurrently across multiple devices with auto-retries, automatic failure screenshots & XML snapshots, screen recording, real-time WebSocket execution console, and exports for **Standalone HTML**, **JUnit XML**, and **Allure JSON**.
- **Built-in Virtual Android Simulator**: Run, inspect, and verify full end-to-end Native + Hybrid WebView scenarios immediately even before connecting a physical Android device or installing Appium.
- **CI/CD & Cloud Device Farms**: Headless `tara run` CLI command plus execution profiles for Local Appium, BrowserStack, Sauce Labs, LambdaTest, and Remote Grids, with GitHub Actions & GitLab CI generators.

## Quick Start

### 1. Build Frontend Bundle
```bash
cd frontend
npm install
npm run build
cd ..
```

### 2. Check Environment Readiness
```bash
cargo run -- doctor
```

### 3. Start TARA Web Platform
```bash
cargo run -- serve --host 127.0.0.1 --port 8080
```
Open `http://127.0.0.1:8080` in your browser.

### 4. Headless CI/CD Execution
```bash
cargo run -- run --profile profile-virtual-sim --parallel 2 --junit reports/junit.xml --html reports/report.html --allure reports/allure.json
```

## Local Android & Appium 2 Setup (Optional for Real Devices)

```bash
npm install -g appium
appium driver install uiautomator2
```
Ensure `ANDROID_HOME` and `adb` (`platform-tools`) are configured on `PATH` or set them inside **Doctor & CI/CD -> Toolchain Overrides**.
