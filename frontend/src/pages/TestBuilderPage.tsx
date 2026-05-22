import { useEffect, useState } from 'react';
import {
  ArrowDown,
  ArrowUp,
  Code2,
  Database as DbIcon,
  Download,
  FileUp,
  FolderPlus,
  KeyRound,
  Play,
  Plus,
  Save,
  Trash2,
} from 'lucide-react';
import { api } from '../api';
import type {
  DeviceInfo,
  EnvironmentProfile,
  ExecutionProfile,
  LocatorEntry,
  LocatorStrategy,
  Project,
  StepAction,
  SwipeDirection,
  TestCase,
  TestStep,
  TestSuite,
} from '../types';

interface Props {
  projects: Project[];
  executionProfiles: ExecutionProfile[];
  devices: DeviceInfo[];
  onReloadProjects: () => Promise<void>;
  onRunStarted: (runId: string) => void;
}

const STRATEGIES: { value: LocatorStrategy; label: string }[] = [
  { value: 'repo_ref', label: 'Repository Ref' },
  { value: 'accessibility_id', label: 'Accessibility ID' },
  { value: 'id', label: 'Resource ID' },
  { value: 'android_uiautomator', label: 'UiAutomator' },
  { value: 'xpath', label: 'XPath' },
  { value: 'css_selector', label: 'CSS (WebView)' },
  { value: 'class_name', label: 'Class Name' },
];

const ACTION_TEMPLATES: { type: StepAction['type']; label: string; create: () => StepAction }[] = [
  { type: 'tap', label: 'Tap Element', create: () => ({ type: 'tap', strategy: 'accessibility_id', selector: '' }) },
  { type: 'type_text', label: 'Type Text', create: () => ({ type: 'type_text', strategy: 'id', selector: '', text: '', clear_first: true }) },
  { type: 'swipe', label: 'Swipe Screen', create: () => ({ type: 'swipe', direction: 'up', percent: 0.6, duration_ms: 400 }) },
  { type: 'scroll_to_text', label: 'Scroll To Text', create: () => ({ type: 'scroll_to_text', text: '' }) },
  { type: 'wait_for_visible', label: 'Wait For Visible', create: () => ({ type: 'wait_for_visible', strategy: 'id', selector: '', timeout_ms: 8000 }) },
  { type: 'wait_for_gone', label: 'Wait For Gone', create: () => ({ type: 'wait_for_gone', strategy: 'id', selector: '', timeout_ms: 8000 }) },
  { type: 'assert_visible', label: 'Assert Visible', create: () => ({ type: 'assert_visible', strategy: 'id', selector: '' }) },
  { type: 'assert_text_equals', label: 'Assert Text Equals', create: () => ({ type: 'assert_text_equals', strategy: 'id', selector: '', expected: '' }) },
  { type: 'assert_text_contains', label: 'Assert Text Contains', create: () => ({ type: 'assert_text_contains', strategy: 'id', selector: '', expected: '' }) },
  { type: 'switch_context', label: 'Switch Context (Native/WebView)', create: () => ({ type: 'switch_context', context_name: 'WEBVIEW_com.tara.shopdemo' }) },
  { type: 'assert_context', label: 'Assert Active Context', create: () => ({ type: 'assert_context', expected_prefix: 'WEBVIEW' }) },
  { type: 'launch_app', label: 'Launch App', create: () => ({ type: 'launch_app', app_id: '' }) },
  { type: 'terminate_app', label: 'Terminate App', create: () => ({ type: 'terminate_app', app_id: '' }) },
  { type: 'deep_link', label: 'Open Deep Link', create: () => ({ type: 'deep_link', url: '', package_name: '' }) },
  { type: 'press_keycode', label: 'Press Keycode (4=Back)', create: () => ({ type: 'press_keycode', keycode: 4 }) },
  { type: 'double_tap', label: 'Double Tap', create: () => ({ type: 'double_tap', strategy: 'accessibility_id', selector: '' }) },
  { type: 'long_press', label: 'Long Press', create: () => ({ type: 'long_press', strategy: 'accessibility_id', selector: '', duration_ms: 800 }) },
  { type: 'tap_coordinates', label: 'Tap Coordinates', create: () => ({ type: 'tap_coordinates', x: 540, y: 960 }) },
  { type: 'take_screenshot', label: 'Take Screenshot', create: () => ({ type: 'take_screenshot', label: 'checkpoint' }) },
  { type: 'sleep', label: 'Sleep (ms)', create: () => ({ type: 'sleep', ms: 1000 }) },
];

export function TestBuilderPage({
  projects,
  executionProfiles,
  devices,
  onReloadProjects,
  onRunStarted,
}: Props) {
  const [selectedProjectId, setSelectedProjectId] = useState<string>('');
  const [suites, setSuites] = useState<TestSuite[]>([]);
  const [selectedSuiteId, setSelectedSuiteId] = useState<string>('');
  const [cases, setCases] = useState<TestCase[]>([]);
  const [selectedCase, setSelectedCase] = useState<TestCase | null>(null);
  const [locators, setLocators] = useState<LocatorEntry[]>([]);
  const [environments, setEnvironments] = useState<EnvironmentProfile[]>([]);
  const [subTab, setSubTab] = useState<'steps' | 'dataset' | 'locators' | 'envs' | 'codegen'>('steps');

  const [selectedProfileId, setSelectedProfileId] = useState<string>('profile-virtual-sim');
  const [selectedEnvId, setSelectedEnvId] = useState<string>('');
  const [selectedDevice, setSelectedDevice] = useState<string>('virtual-pixel-8');

  const [codegenLang, setCodegenLang] = useState<'wdio_ts' | 'appium_python' | 'rust_tara'>('wdio_ts');
  const [generatedCode, setGeneratedCode] = useState<string>('');
  const [statusMsg, setStatusMsg] = useState<string>('');

  const [newProjName, setNewProjName] = useState('');
  const [newProjPkg, setNewProjPkg] = useState('app.moneyku.moneyku');
  const [newProjAct, setNewProjAct] = useState('.MainActivity');
  const [editProjPkg, setEditProjPkg] = useState('');
  const [editProjAct, setEditProjAct] = useState('');
  const [newSuiteName, setNewSuiteName] = useState('');
  const [newCaseName, setNewCaseName] = useState('');

  const [locForm, setLocForm] = useState({ name: '', screen: 'Main', strategy: 'id' as LocatorStrategy, selector: '', notes: '' });
  const [envName, setEnvName] = useState('');
  const [envVarsText, setEnvVarsText] = useState('email=qa@example.com\npassword=Secret123');
  const [datasetText, setDatasetText] = useState('[]');

  useEffect(() => {
    if (!selectedProjectId && projects.length > 0) {
      setSelectedProjectId(projects[0].id);
    }
  }, [projects, selectedProjectId]);

  useEffect(() => {
    if (!selectedProjectId) return;
    const proj = projects.find((p) => p.id === selectedProjectId);
    if (proj) {
      setEditProjPkg(proj.app_package);
      setEditProjAct(proj.app_activity);
    }
    void loadProjectAssets(selectedProjectId);
  }, [selectedProjectId, projects]);

  useEffect(() => {
    if (!selectedSuiteId) {
      setCases([]);
      setSelectedCase(null);
      return;
    }
    void loadCases(selectedSuiteId);
  }, [selectedSuiteId]);

  useEffect(() => {
    if (selectedCase) {
      setDatasetText(JSON.stringify(selectedCase.dataset, null, 2));
    }
  }, [selectedCase?.id]);

  useEffect(() => {
    if (subTab === 'codegen' && selectedCase) {
      api.codegen(selectedCase.id, codegenLang).then((r) => setGeneratedCode(r.code)).catch(() => {});
    }
  }, [subTab, codegenLang, selectedCase?.id]);

  async function loadProjectAssets(pid: string) {
    const [s, l, e] = await Promise.all([
      api.listSuites(pid),
      api.listLocators(pid),
      api.listEnvironments(pid),
    ]);
    setSuites(s);
    setLocators(l);
    setEnvironments(e);
    if (s.length > 0) {
      setSelectedSuiteId(s[0].id);
    } else {
      setSelectedSuiteId('');
    }
    if (e.length > 0) {
      setSelectedEnvId(e[0].id);
    }
  }

  async function loadCases(sid: string) {
    const c = await api.listTestCases(sid);
    setCases(c);
    setSelectedCase(c[0] ?? null);
  }

  async function handleCreateProject() {
    if (!newProjName.trim()) return;
    const p = await api.createProject({
      name: newProjName.trim(),
      app_package: newProjPkg.trim() || 'com.example.app',
      app_activity: newProjAct.trim() || '.MainActivity',
    });
    setNewProjName('');
    await onReloadProjects();
    setSelectedProjectId(p.id);
  }

  async function handleUpdateProjectPackage() {
    const proj = projects.find((p) => p.id === selectedProjectId);
    if (!proj) return;
    await api.updateProject(proj.id, {
      name: proj.name,
      description: proj.description,
      app_package: editProjPkg.trim(),
      app_activity: editProjAct.trim(),
      platform: proj.platform,
    });
    await onReloadProjects();
    setStatusMsg('Updated project app package & activity');
    setTimeout(() => setStatusMsg(''), 2500);
  }

  async function handleCreateSuite() {
    if (!newSuiteName.trim() || !selectedProjectId) return;
    const s = await api.createSuite({ project_id: selectedProjectId, name: newSuiteName.trim() });
    setNewSuiteName('');
    const list = await api.listSuites(selectedProjectId);
    setSuites(list);
    setSelectedSuiteId(s.id);
  }

  async function handleCreateCase() {
    if (!newCaseName.trim() || !selectedSuiteId) return;
    const created = await api.createTestCase({
      suite_id: selectedSuiteId,
      name: newCaseName.trim(),
      steps: [
        {
          id: crypto.randomUUID(),
          name: 'Launch App',
          action: { type: 'launch_app', app_id: '' },
          disabled: false,
          continue_on_fail: false,
          screenshot_after: true,
        },
      ],
    });
    setNewCaseName('');
    await loadCases(selectedSuiteId);
    setSelectedCase(created);
  }

  async function handleSaveCase() {
    if (!selectedCase) return;
    let parsedDataset = selectedCase.dataset;
    try {
      parsedDataset = JSON.parse(datasetText);
    } catch {
      setStatusMsg('Invalid JSON in Dataset tab');
      return;
    }
    const updated = await api.updateTestCase(selectedCase.id, {
      ...selectedCase,
      dataset: parsedDataset,
    });
    setSelectedCase(updated);
    setCases((prev) => prev.map((c) => (c.id === updated.id ? updated : c)));
    setStatusMsg('Saved test case successfully');
    setTimeout(() => setStatusMsg(''), 2500);
  }

  function addStep(actionType: StepAction['type']) {
    if (!selectedCase) return;
    const tpl = ACTION_TEMPLATES.find((t) => t.type === actionType) ?? ACTION_TEMPLATES[0];
    const step: TestStep = {
      id: crypto.randomUUID(),
      name: tpl.label,
      action: tpl.create(),
      disabled: false,
      continue_on_fail: false,
      screenshot_after: false,
    };
    setSelectedCase({ ...selectedCase, steps: [...selectedCase.steps, step] });
  }

  function updateStep(index: number, patch: Partial<TestStep>) {
    if (!selectedCase) return;
    const next = [...selectedCase.steps];
    next[index] = { ...next[index], ...patch };
    setSelectedCase({ ...selectedCase, steps: next });
  }

  function moveStep(index: number, dir: -1 | 1) {
    if (!selectedCase) return;
    const target = index + dir;
    if (target < 0 || target >= selectedCase.steps.length) return;
    const next = [...selectedCase.steps];
    [next[index], next[target]] = [next[target], next[index]];
    setSelectedCase({ ...selectedCase, steps: next });
  }

  function removeStep(index: number) {
    if (!selectedCase) return;
    setSelectedCase({
      ...selectedCase,
      steps: selectedCase.steps.filter((_, i) => i !== index),
    });
  }

  async function handleRun(scope: 'case' | 'suite') {
    if (!selectedProjectId) return;
    const run = await api.startRun({
      project_id: selectedProjectId,
      suite_id: scope === 'suite' ? selectedSuiteId : undefined,
      test_case_ids: scope === 'case' && selectedCase ? [selectedCase.id] : undefined,
      execution_profile_id: selectedProfileId,
      environment_id: selectedEnvId || undefined,
      device_udids: [selectedDevice],
      parallel_workers: 2,
    });
    onRunStarted(run.id);
  }

  async function handleExportYaml() {
    if (!selectedSuiteId) return;
    const yaml = await api.exportSuiteYaml(selectedSuiteId);
    const blob = new Blob([yaml], { type: 'text/yaml' });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `tara-suite-${selectedSuiteId.slice(0, 8)}.yaml`;
    a.click();
    URL.revokeObjectURL(url);
  }

  async function handleImportYaml(e: React.ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0];
    if (!file || !selectedProjectId) return;
    const text = await file.text();
    const res = await api.importSuiteYaml(selectedProjectId, text);
    await loadProjectAssets(selectedProjectId);
    setSelectedSuiteId(res.suite.id);
  }

  async function handleCreateLocator() {
    if (!selectedProjectId || !locForm.name.trim() || !locForm.selector.trim()) return;
    await api.createLocator({
      project_id: selectedProjectId,
      name: locForm.name.trim(),
      screen: locForm.screen.trim(),
      strategy: locForm.strategy,
      selector: locForm.selector.trim(),
      notes: locForm.notes,
    });
    setLocForm({ name: '', screen: 'Main', strategy: 'id', selector: '', notes: '' });
    setLocators(await api.listLocators(selectedProjectId));
  }

  async function handleCreateEnv() {
    if (!selectedProjectId || !envName.trim()) return;
    const variables: Record<string, string> = {};
    for (const line of envVarsText.split('\n')) {
      const idx = line.indexOf('=');
      if (idx > 0) {
        variables[line.slice(0, idx).trim()] = line.slice(idx + 1).trim();
      }
    }
    await api.createEnvironment({ project_id: selectedProjectId, name: envName.trim(), variables });
    setEnvName('');
    setEnvironments(await api.listEnvironments(selectedProjectId));
  }

  return (
    <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
      <div className="space-y-4 lg:col-span-3">
        <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
          <label className="text-xs font-semibold uppercase tracking-wider text-slate-400">
            Project
          </label>
          <select
            value={selectedProjectId}
            onChange={(e) => setSelectedProjectId(e.target.value)}
            className="mt-1.5 w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white"
          >
            {projects.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
          <div className="mt-2 grid grid-cols-2 gap-1.5">
            <input
              value={editProjPkg}
              onChange={(e) => setEditProjPkg(e.target.value)}
              placeholder="appPackage"
              className="rounded-lg border border-slate-800 bg-slate-950 px-2 py-1 font-mono text-[11px] text-cyan-300"
            />
            <input
              value={editProjAct}
              onChange={(e) => setEditProjAct(e.target.value)}
              placeholder="appActivity"
              className="rounded-lg border border-slate-800 bg-slate-950 px-2 py-1 font-mono text-[11px] text-cyan-300"
            />
          </div>
          <button
            onClick={handleUpdateProjectPackage}
            className="mt-1.5 w-full rounded-lg border border-slate-800 bg-slate-950 py-1 text-[11px] font-medium text-slate-300 hover:bg-slate-800"
          >
            Save App Package/Activity
          </button>
          <div className="mt-3 space-y-1.5 border-t border-slate-800 pt-2.5">
            <div className="flex gap-2">
              <input
                value={newProjName}
                onChange={(e) => setNewProjName(e.target.value)}
                placeholder="New project name..."
                className="w-full rounded-lg border border-slate-800 bg-slate-950 px-2.5 py-1.5 text-xs text-white"
              />
              <button
                onClick={handleCreateProject}
                className="rounded-lg bg-slate-800 p-2 text-slate-200 hover:bg-slate-700"
                title="Create Project"
              >
                <FolderPlus className="h-4 w-4" />
              </button>
            </div>
            <div className="grid grid-cols-2 gap-1.5">
              <input
                value={newProjPkg}
                onChange={(e) => setNewProjPkg(e.target.value)}
                placeholder="appPackage"
                className="rounded-lg border border-slate-800 bg-slate-950 px-2 py-1 font-mono text-[10px] text-slate-300"
              />
              <input
                value={newProjAct}
                onChange={(e) => setNewProjAct(e.target.value)}
                placeholder="appActivity"
                className="rounded-lg border border-slate-800 bg-slate-950 px-2 py-1 font-mono text-[10px] text-slate-300"
              />
            </div>
          </div>
        </div>

        <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-wider text-slate-400">
              Test Suites
            </span>
            <div className="flex items-center gap-1">
              <button
                onClick={handleExportYaml}
                className="rounded p-1 text-slate-400 hover:bg-slate-800 hover:text-white"
                title="Export Suite YAML"
              >
                <Download className="h-3.5 w-3.5" />
              </button>
              <label
                className="cursor-pointer rounded p-1 text-slate-400 hover:bg-slate-800 hover:text-white"
                title="Import Suite YAML"
              >
                <FileUp className="h-3.5 w-3.5" />
                <input type="file" accept=".yaml,.yml" onChange={handleImportYaml} className="hidden" />
              </label>
            </div>
          </div>
          <div className="mt-2 space-y-1">
            {suites.map((s) => (
              <button
                key={s.id}
                onClick={() => setSelectedSuiteId(s.id)}
                className={`w-full rounded-lg px-3 py-2 text-left text-xs font-medium transition ${
                  s.id === selectedSuiteId
                    ? 'bg-indigo-600/20 text-indigo-300 border border-indigo-500/40'
                    : 'text-slate-300 hover:bg-slate-800'
                }`}
              >
                {s.name}
              </button>
            ))}
          </div>
          <div className="mt-3 flex gap-2">
            <input
              value={newSuiteName}
              onChange={(e) => setNewSuiteName(e.target.value)}
              placeholder="New suite..."
              className="w-full rounded-lg border border-slate-800 bg-slate-950 px-2.5 py-1.5 text-xs text-white"
            />
            <button
              onClick={handleCreateSuite}
              className="rounded-lg bg-slate-800 p-2 text-slate-200 hover:bg-slate-700"
            >
              <Plus className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>

        <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="text-xs font-semibold uppercase tracking-wider text-slate-400">
            Test Cases ({cases.length})
          </div>
          <div className="mt-2 space-y-1">
            {cases.map((tc) => (
              <div
                key={tc.id}
                className={`flex items-center justify-between rounded-lg px-2.5 py-2 text-xs transition ${
                  selectedCase?.id === tc.id
                    ? 'bg-cyan-500/15 text-cyan-300 border border-cyan-500/30'
                    : 'text-slate-300 hover:bg-slate-800'
                }`}
              >
                <button
                  onClick={() => setSelectedCase(tc)}
                  className="flex-1 truncate text-left font-medium"
                >
                  {tc.name}
                </button>
                <button
                  onClick={async () => {
                    await api.deleteTestCase(tc.id);
                    await loadCases(selectedSuiteId);
                  }}
                  className="ml-1 text-slate-500 hover:text-rose-400"
                >
                  <Trash2 className="h-3.5 w-3.5" />
                </button>
              </div>
            ))}
          </div>
          <div className="mt-3 flex gap-2">
            <input
              value={newCaseName}
              onChange={(e) => setNewCaseName(e.target.value)}
              placeholder="New test case..."
              className="w-full rounded-lg border border-slate-800 bg-slate-950 px-2.5 py-1.5 text-xs text-white"
            />
            <button
              onClick={handleCreateCase}
              className="rounded-lg bg-indigo-600 p-2 text-white hover:bg-indigo-500"
            >
              <Plus className="h-3.5 w-3.5" />
            </button>
          </div>
        </div>
      </div>

      <div className="space-y-4 lg:col-span-9">
        <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
          <div className="flex flex-wrap items-center gap-2">
            <select
              value={selectedProfileId}
              onChange={(e) => setSelectedProfileId(e.target.value)}
              className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
            >
              {executionProfiles.map((ep) => (
                <option key={ep.id} value={ep.id}>
                  {ep.name}
                </option>
              ))}
            </select>
            <select
              value={selectedDevice}
              onChange={(e) => setSelectedDevice(e.target.value)}
              className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
            >
              {devices.map((d) => (
                <option key={d.udid} value={d.udid}>
                  {d.model} ({d.udid})
                </option>
              ))}
            </select>
            <select
              value={selectedEnvId}
              onChange={(e) => setSelectedEnvId(e.target.value)}
              className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
            >
              <option value="">No Env Vars</option>
              {environments.map((ev) => (
                <option key={ev.id} value={ev.id}>
                  Env: {ev.name}
                </option>
              ))}
            </select>
          </div>

          <div className="flex items-center gap-2">
            {statusMsg && <span className="text-xs font-medium text-emerald-400">{statusMsg}</span>}
            {selectedCase && (
              <>
                <button
                  onClick={handleSaveCase}
                  className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-800 px-3.5 py-2 text-xs font-semibold text-white hover:bg-slate-700"
                >
                  <Save className="h-3.5 w-3.5" />
                  Save Case
                </button>
                <button
                  onClick={() => handleRun('case')}
                  className="inline-flex items-center gap-1.5 rounded-xl bg-cyan-600 px-3.5 py-2 text-xs font-semibold text-white hover:bg-cyan-500"
                >
                  <Play className="h-3.5 w-3.5" />
                  Run Case
                </button>
              </>
            )}
            <button
              onClick={() => handleRun('suite')}
              className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-3.5 py-2 text-xs font-semibold text-white hover:bg-indigo-500"
            >
              <Play className="h-3.5 w-3.5" />
              Run Suite
            </button>
          </div>
        </div>

        <div className="flex flex-wrap gap-2 border-b border-slate-800 pb-2">
          {[
            { id: 'steps', label: 'Visual Steps', icon: <Play className="h-3.5 w-3.5" /> },
            { id: 'dataset', label: 'Data-Driven Rows', icon: <DbIcon className="h-3.5 w-3.5" /> },
            { id: 'locators', label: `Locator Repo (${locators.length})`, icon: <KeyRound className="h-3.5 w-3.5" /> },
            { id: 'envs', label: `Environments (${environments.length})`, icon: <DbIcon className="h-3.5 w-3.5" /> },
            { id: 'codegen', label: 'Export Code', icon: <Code2 className="h-3.5 w-3.5" /> },
          ].map((tab) => (
            <button
              key={tab.id}
              onClick={() => setSubTab(tab.id as typeof subTab)}
              className={`inline-flex items-center gap-1.5 rounded-xl px-3.5 py-2 text-xs font-medium transition ${
                subTab === tab.id
                  ? 'bg-indigo-600 text-white'
                  : 'bg-slate-900 text-slate-400 hover:bg-slate-800 hover:text-white'
              }`}
            >
              {tab.icon}
              {tab.label}
            </button>
          ))}
        </div>

        {subTab === 'steps' && selectedCase && (
          <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <div className="grid grid-cols-1 gap-3 md:grid-cols-4">
              <div className="md:col-span-2">
                <label className="text-xs text-slate-400">Case Name</label>
                <input
                  value={selectedCase.name}
                  onChange={(e) => setSelectedCase({ ...selectedCase, name: e.target.value })}
                  className="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-white"
                />
              </div>
              <div>
                <label className="text-xs text-slate-400">Priority</label>
                <select
                  value={selectedCase.priority}
                  onChange={(e) => setSelectedCase({ ...selectedCase, priority: e.target.value })}
                  className="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-white"
                >
                  <option value="critical">Critical</option>
                  <option value="high">High</option>
                  <option value="medium">Medium</option>
                  <option value="low">Low</option>
                </select>
              </div>
              <div>
                <label className="text-xs text-slate-400">Auto Retries</label>
                <input
                  type="number"
                  min={0}
                  max={5}
                  value={selectedCase.retry_count}
                  onChange={(e) =>
                    setSelectedCase({ ...selectedCase, retry_count: Number(e.target.value) || 0 })
                  }
                  className="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-sm text-white"
                />
              </div>
            </div>

            <div className="space-y-2.5">
              {selectedCase.steps.map((step, idx) => (
                <StepRow
                  key={step.id}
                  step={step}
                  index={idx}
                  locators={locators}
                  onChange={(patch) => updateStep(idx, patch)}
                  onMove={(dir) => moveStep(idx, dir)}
                  onDelete={() => removeStep(idx)}
                />
              ))}
            </div>

            <div className="flex flex-wrap items-center gap-2 rounded-xl border border-dashed border-slate-700 bg-slate-950/60 p-3">
              <span className="text-xs font-medium text-slate-400">Add Action:</span>
              {ACTION_TEMPLATES.map((tpl) => (
                <button
                  key={tpl.type}
                  onClick={() => addStep(tpl.type)}
                  className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1 text-xs text-slate-300 hover:border-indigo-500/50 hover:text-white"
                >
                  + {tpl.label}
                </button>
              ))}
            </div>
          </div>
        )}

        {subTab === 'dataset' && selectedCase && (
          <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-3">
            <div className="flex items-center justify-between">
              <div>
                <h3 className="text-sm font-semibold text-white">Data-Driven Test Dataset (JSON Array)</h3>
                <p className="text-xs text-slate-400">
                  Each object runs the test case as a separate iteration with {'{{key}}'} interpolation.
                </p>
              </div>
              <button
                onClick={handleSaveCase}
                className="rounded-xl bg-indigo-600 px-4 py-2 text-xs font-semibold text-white"
              >
                Save Dataset
              </button>
            </div>
            <textarea
              value={datasetText}
              onChange={(e) => setDatasetText(e.target.value)}
              rows={12}
              className="w-full rounded-xl border border-slate-800 bg-slate-950 p-3 font-mono text-xs text-emerald-300"
            />
          </div>
        )}

        {subTab === 'locators' && (
          <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <h3 className="text-sm font-semibold text-white">Shared Locator Repository</h3>
            <div className="grid grid-cols-1 gap-2 md:grid-cols-5">
              <input
                value={locForm.name}
                onChange={(e) => setLocForm({ ...locForm, name: e.target.value })}
                placeholder="Key e.g. login.btn_submit"
                className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
              />
              <input
                value={locForm.screen}
                onChange={(e) => setLocForm({ ...locForm, screen: e.target.value })}
                placeholder="Screen"
                className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
              />
              <select
                value={locForm.strategy}
                onChange={(e) =>
                  setLocForm({ ...locForm, strategy: e.target.value as LocatorStrategy })
                }
                className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
              >
                {STRATEGIES.filter((s) => s.value !== 'repo_ref').map((s) => (
                  <option key={s.value} value={s.value}>
                    {s.label}
                  </option>
                ))}
              </select>
              <input
                value={locForm.selector}
                onChange={(e) => setLocForm({ ...locForm, selector: e.target.value })}
                placeholder="Selector value"
                className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
              />
              <button
                onClick={handleCreateLocator}
                className="rounded-lg bg-indigo-600 px-3 py-2 text-xs font-semibold text-white hover:bg-indigo-500"
              >
                + Add Locator
              </button>
            </div>

            <div className="overflow-x-auto">
              <table className="w-full text-left text-xs">
                <thead className="border-b border-slate-800 text-slate-400">
                  <tr>
                    <th className="py-2 pr-3">Name</th>
                    <th className="py-2 pr-3">Screen</th>
                    <th className="py-2 pr-3">Strategy</th>
                    <th className="py-2 pr-3">Selector</th>
                    <th className="py-2"></th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-800/70">
                  {locators.map((loc) => (
                    <tr key={loc.id}>
                      <td className="py-2.5 pr-3 font-mono font-semibold text-cyan-300">{loc.name}</td>
                      <td className="py-2.5 pr-3 text-slate-300">{loc.screen}</td>
                      <td className="py-2.5 pr-3 text-slate-400">{loc.strategy}</td>
                      <td className="py-2.5 pr-3 font-mono text-slate-200">{loc.selector}</td>
                      <td className="py-2.5 text-right">
                        <button
                          onClick={async () => {
                            await api.deleteLocator(loc.id);
                            setLocators(await api.listLocators(selectedProjectId));
                          }}
                          className="text-slate-500 hover:text-rose-400"
                        >
                          <Trash2 className="h-3.5 w-3.5" />
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}

        {subTab === 'envs' && (
          <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <h3 className="text-sm font-semibold text-white">Environment Variables</h3>
            <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
              <input
                value={envName}
                onChange={(e) => setEnvName(e.target.value)}
                placeholder="Profile name e.g. QA-Staging"
                className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
              />
              <textarea
                value={envVarsText}
                onChange={(e) => setEnvVarsText(e.target.value)}
                rows={3}
                placeholder="KEY=VALUE per line"
                className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-xs text-slate-200"
              />
              <button
                onClick={handleCreateEnv}
                className="h-10 rounded-lg bg-indigo-600 px-4 text-xs font-semibold text-white hover:bg-indigo-500"
              >
                + Save Environment
              </button>
            </div>

            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              {environments.map((env) => (
                <div key={env.id} className="rounded-xl border border-slate-800 bg-slate-950/60 p-4">
                  <div className="flex items-center justify-between">
                    <span className="font-semibold text-white">{env.name}</span>
                    <button
                      onClick={async () => {
                        await api.deleteEnvironment(env.id);
                        setEnvironments(await api.listEnvironments(selectedProjectId));
                      }}
                      className="text-slate-500 hover:text-rose-400"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                  <div className="mt-2 space-y-1 font-mono text-xs text-slate-300">
                    {Object.entries(env.variables).map(([k, v]) => (
                      <div key={k}>
                        <span className="text-cyan-400">{k}</span> = {v}
                      </div>
                    ))}
                  </div>
                </div>
              ))}
            </div>
          </div>
        )}

        {subTab === 'codegen' && selectedCase && (
          <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
            <div className="flex items-center justify-between">
              <div className="flex gap-2">
                {(['wdio_ts', 'appium_python', 'rust_tara'] as const).map((lang) => (
                  <button
                    key={lang}
                    onClick={() => setCodegenLang(lang)}
                    className={`rounded-lg px-3 py-1.5 text-xs font-semibold ${
                      codegenLang === lang
                        ? 'bg-indigo-600 text-white'
                        : 'bg-slate-800 text-slate-300'
                    }`}
                  >
                    {lang === 'wdio_ts'
                      ? 'WebdriverIO TypeScript'
                      : lang === 'appium_python'
                        ? 'Appium Python'
                        : 'Rust TARA JSON'}
                  </button>
                ))}
              </div>
              <button
                onClick={() => navigator.clipboard.writeText(generatedCode)}
                className="rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs text-white hover:bg-slate-700"
              >
                Copy Code
              </button>
            </div>
            <pre className="max-h-[480px] overflow-auto rounded-xl border border-slate-800 bg-slate-950 p-4 font-mono text-xs text-cyan-200">
              {generatedCode}
            </pre>
          </div>
        )}
      </div>
    </div>
  );
}

function StepRow({
  step,
  index,
  locators,
  onChange,
  onMove,
  onDelete,
}: {
  step: TestStep;
  index: number;
  locators: LocatorEntry[];
  onChange: (patch: Partial<TestStep>) => void;
  onMove: (dir: -1 | 1) => void;
  onDelete: () => void;
}) {
  const action = step.action;
  const setAction = (next: StepAction) => onChange({ action: next });

  return (
    <div
      className={`rounded-xl border p-3 ${
        step.disabled
          ? 'border-slate-800/60 bg-slate-950/30 opacity-60'
          : 'border-slate-800 bg-slate-950/70'
      }`}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex items-center gap-2">
          <span className="flex h-6 w-6 items-center justify-center rounded-md bg-slate-800 font-mono text-xs font-bold text-indigo-300">
            {index + 1}
          </span>
          <span className="rounded bg-indigo-500/15 px-2 py-0.5 font-mono text-[11px] font-semibold text-indigo-300">
            {action.type}
          </span>
          <input
            value={step.name}
            onChange={(e) => onChange({ name: e.target.value })}
            className="rounded border border-transparent bg-transparent px-1.5 py-0.5 text-sm font-medium text-white focus:border-slate-700 focus:bg-slate-900"
          />
        </div>

        <div className="flex items-center gap-2 text-xs text-slate-400">
          <label className="inline-flex items-center gap-1 cursor-pointer">
            <input
              type="checkbox"
              checked={step.screenshot_after}
              onChange={(e) => onChange({ screenshot_after: e.target.checked })}
            />
            Shot
          </label>
          <label className="inline-flex items-center gap-1 cursor-pointer">
            <input
              type="checkbox"
              checked={step.disabled}
              onChange={(e) => onChange({ disabled: e.target.checked })}
            />
            Skip
          </label>
          <button onClick={() => onMove(-1)} className="rounded p-1 hover:bg-slate-800 hover:text-white">
            <ArrowUp className="h-3.5 w-3.5" />
          </button>
          <button onClick={() => onMove(1)} className="rounded p-1 hover:bg-slate-800 hover:text-white">
            <ArrowDown className="h-3.5 w-3.5" />
          </button>
          <button onClick={onDelete} className="rounded p-1 hover:bg-slate-800 hover:text-rose-400">
            <Trash2 className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div className="mt-2.5 grid grid-cols-1 gap-2 sm:grid-cols-3">
        {'strategy' in action && (
          <>
            <select
              value={action.strategy}
              onChange={(e) => setAction({ ...action, strategy: e.target.value as LocatorStrategy })}
              className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 text-xs text-slate-200"
            >
              {STRATEGIES.map((s) => (
                <option key={s.value} value={s.value}>
                  {s.label}
                </option>
              ))}
            </select>
            {action.strategy === 'repo_ref' ? (
              <select
                value={action.selector}
                onChange={(e) => setAction({ ...action, selector: e.target.value })}
                className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-cyan-300"
              >
                <option value="">-- pick repo locator --</option>
                {locators.map((l) => (
                  <option key={l.id} value={l.name}>
                    {l.name} ({l.strategy})
                  </option>
                ))}
              </select>
            ) : (
              <input
                value={action.selector}
                onChange={(e) => setAction({ ...action, selector: e.target.value })}
                placeholder="Selector"
                className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-slate-200"
              />
            )}
          </>
        )}

        {'text' in action && (
          <input
            value={action.text}
            onChange={(e) => setAction({ ...action, text: e.target.value })}
            placeholder="Text or {{var}}"
            className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-emerald-300"
          />
        )}

        {'expected' in action && (
          <input
            value={action.expected}
            onChange={(e) => setAction({ ...action, expected: e.target.value })}
            placeholder="Expected text"
            className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-emerald-300"
          />
        )}

        {action.type === 'swipe' && (
          <>
            <select
              value={action.direction}
              onChange={(e) => setAction({ ...action, direction: e.target.value as SwipeDirection })}
              className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 text-xs text-white"
            >
              <option value="up">Swipe Up</option>
              <option value="down">Swipe Down</option>
              <option value="left">Swipe Left</option>
              <option value="right">Swipe Right</option>
            </select>
            <input
              type="number"
              step="0.1"
              value={action.percent}
              onChange={(e) => setAction({ ...action, percent: Number(e.target.value) || 0.5 })}
              className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 text-xs text-white"
            />
          </>
        )}

        {action.type === 'switch_context' && (
          <input
            value={action.context_name}
            onChange={(e) => setAction({ ...action, context_name: e.target.value })}
            placeholder="NATIVE_APP or WEBVIEW_..."
            className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-cyan-300 sm:col-span-2"
          />
        )}

        {action.type === 'assert_context' && (
          <input
            value={action.expected_prefix}
            onChange={(e) => setAction({ ...action, expected_prefix: e.target.value })}
            placeholder="WEBVIEW or NATIVE_APP"
            className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-cyan-300 sm:col-span-2"
          />
        )}

        {action.type === 'press_keycode' && (
          <input
            type="number"
            value={action.keycode}
            onChange={(e) => setAction({ ...action, keycode: Number(e.target.value) || 4 })}
            className="rounded-lg border border-slate-800 bg-slate-900 px-2.5 py-1.5 text-xs text-white"
          />
        )}
      </div>
    </div>
  );
}
