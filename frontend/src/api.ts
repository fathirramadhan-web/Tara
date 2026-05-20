import type {
  AnalyticsSummary,
  ApkArtifact,
  AppiumServerConfig,
  AppiumServerStatus,
  DeviceInfo,
  DoctorReport,
  EnvironmentProfile,
  ExecutionProfile,
  InspectorSnapshotPayload,
  LocatorEntry,
  LocatorStrategy,
  Project,
  SettingsPayload,
  SwipeDirection,
  TestCase,
  TestRun,
  TestSuite,
} from './types';

async function req<T>(url: string, init?: RequestInit): Promise<T> {
  const hasBody = init?.body !== undefined && init?.body !== null;
  const headers: Record<string, string> = {
    ...(hasBody ? { 'Content-Type': 'application/json' } : {}),
    ...((init?.headers as Record<string, string>) || {}),
  };
  const res = await fetch(url, {
    ...init,
    headers,
  });
  if (!res.ok) {
    let msg = `HTTP ${res.status}`;
    try {
      const err = await res.json();
      msg = err.error || msg;
    } catch {
    }
    throw new Error(msg);
  }
  if (res.status === 204) return undefined as T;
  return res.json();
}

export const api = {
  health: () => req<{ status: string; service: string; version: string }>('/api/health'),
  doctor: () => req<DoctorReport>('/api/doctor'),
  analytics: () => req<AnalyticsSummary>('/api/analytics'),
  getSettings: () => req<SettingsPayload>('/api/settings'),
  saveSettings: (body: SettingsPayload) =>
    req<SettingsPayload>('/api/settings', { method: 'POST', body: JSON.stringify(body) }),

  listProjects: () => req<Project[]>('/api/projects'),
  createProject: (body: Partial<Project>) =>
    req<Project>('/api/projects', { method: 'POST', body: JSON.stringify(body) }),
  updateProject: (id: string, body: Partial<Project>) =>
    req<Project>(`/api/projects/${id}`, { method: 'PUT', body: JSON.stringify(body) }),
  deleteProject: (id: string) => req<void>(`/api/projects/${id}`, { method: 'DELETE' }),

  listSuites: (projectId?: string) =>
    req<TestSuite[]>(projectId ? `/api/suites?project_id=${projectId}` : '/api/suites'),
  createSuite: (body: Partial<TestSuite>) =>
    req<TestSuite>('/api/suites', { method: 'POST', body: JSON.stringify(body) }),
  deleteSuite: (id: string) => req<void>(`/api/suites/${id}`, { method: 'DELETE' }),
  exportSuiteYaml: async (id: string) => {
    const r = await fetch(`/api/suites/${id}/export/yaml`);
    return r.text();
  },
  importSuiteYaml: (projectId: string, yaml: string) =>
    req<{ suite: TestSuite; test_cases: TestCase[] }>(`/api/projects/${projectId}/import/yaml`, {
      method: 'POST',
      body: JSON.stringify({ yaml }),
    }),

  listTestCases: (suiteId?: string) =>
    req<TestCase[]>(suiteId ? `/api/test-cases?suite_id=${suiteId}` : '/api/test-cases'),
  getTestCase: (id: string) => req<TestCase>(`/api/test-cases/${id}`),
  createTestCase: (body: Partial<TestCase>) =>
    req<TestCase>('/api/test-cases', { method: 'POST', body: JSON.stringify(body) }),
  updateTestCase: (id: string, body: Partial<TestCase>) =>
    req<TestCase>(`/api/test-cases/${id}`, { method: 'PUT', body: JSON.stringify(body) }),
  deleteTestCase: (id: string) => req<void>(`/api/test-cases/${id}`, { method: 'DELETE' }),
  codegen: (id: string, lang: 'wdio_ts' | 'appium_python' | 'rust_tara') =>
    req<{ lang: string; code: string }>(`/api/test-cases/${id}/codegen?lang=${lang}`),

  listLocators: (projectId?: string) =>
    req<LocatorEntry[]>(projectId ? `/api/locators?project_id=${projectId}` : '/api/locators'),
  createLocator: (body: Partial<LocatorEntry>) =>
    req<LocatorEntry>('/api/locators', { method: 'POST', body: JSON.stringify(body) }),
  updateLocator: (id: string, body: Partial<LocatorEntry>) =>
    req<LocatorEntry>(`/api/locators/${id}`, { method: 'PUT', body: JSON.stringify(body) }),
  deleteLocator: (id: string) => req<void>(`/api/locators/${id}`, { method: 'DELETE' }),

  listEnvironments: (projectId?: string) =>
    req<EnvironmentProfile[]>(
      projectId ? `/api/environments?project_id=${projectId}` : '/api/environments'
    ),
  createEnvironment: (body: Partial<EnvironmentProfile>) =>
    req<EnvironmentProfile>('/api/environments', { method: 'POST', body: JSON.stringify(body) }),
  updateEnvironment: (id: string, body: Partial<EnvironmentProfile>) =>
    req<EnvironmentProfile>(`/api/environments/${id}`, {
      method: 'PUT',
      body: JSON.stringify(body),
    }),
  deleteEnvironment: (id: string) => req<void>(`/api/environments/${id}`, { method: 'DELETE' }),

  listExecutionProfiles: () => req<ExecutionProfile[]>('/api/execution-profiles'),
  createExecutionProfile: (body: Partial<ExecutionProfile>) =>
    req<ExecutionProfile>('/api/execution-profiles', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  updateExecutionProfile: (id: string, body: Partial<ExecutionProfile>) =>
    req<ExecutionProfile>(`/api/execution-profiles/${id}`, {
      method: 'PUT',
      body: JSON.stringify(body),
    }),
  deleteExecutionProfile: (id: string) =>
    req<void>(`/api/execution-profiles/${id}`, { method: 'DELETE' }),

  listDevices: () => req<DeviceInfo[]>('/api/devices'),
  connectDevice: (target: string) =>
    req<{ ok: boolean; outputs: string[] }>('/api/devices/connect', {
      method: 'POST',
      body: JSON.stringify({ target }),
    }),
  disconnectDevice: (udid: string) =>
    req<{ ok: boolean; output: string }>(`/api/devices/${encodeURIComponent(udid)}/disconnect`, {
      method: 'POST',
    }),
  installApk: (udid: string, apkId: string) =>
    req<{ ok: boolean; output: string }>(`/api/devices/${encodeURIComponent(udid)}/install-apk`, {
      method: 'POST',
      body: JSON.stringify({ apk_id: apkId }),
    }),
  uninstallPkg: (udid: string, packageName: string) =>
    req<{ ok: boolean; output: string }>(`/api/devices/${encodeURIComponent(udid)}/uninstall`, {
      method: 'POST',
      body: JSON.stringify({ package_name: packageName }),
    }),
  getLogcat: (udid: string) => req<string[]>(`/api/devices/${encodeURIComponent(udid)}/logcat`),
  startLogcat: (udid: string, tagFilter?: string) =>
    req<{ ok: boolean }>(`/api/devices/${encodeURIComponent(udid)}/logcat/start`, {
      method: 'POST',
      body: JSON.stringify({ tag_filter: tagFilter || null }),
    }),
  stopLogcat: (udid: string) =>
    req<{ ok: boolean }>(`/api/devices/${encodeURIComponent(udid)}/logcat/stop`, { method: 'POST' }),

  listApks: () => req<ApkArtifact[]>('/api/apks'),
  uploadApk: async (file: File, packageName: string, versionName: string) => {
    const fd = new FormData();
    fd.append('file', file);
    fd.append('package_name', packageName);
    fd.append('version_name', versionName);
    const res = await fetch('/api/apks', { method: 'POST', body: fd });
    if (!res.ok) throw new Error(`Upload failed: HTTP ${res.status}`);
    return res.json() as Promise<ApkArtifact>;
  },
  deleteApk: (id: string) => req<void>(`/api/apks/${id}`, { method: 'DELETE' }),

  listAppiumServers: () => req<AppiumServerStatus[]>('/api/appium-servers'),
  upsertAppiumServer: (cfg: AppiumServerConfig) =>
    req<AppiumServerStatus>('/api/appium-servers', { method: 'POST', body: JSON.stringify(cfg) }),
  startAppiumServer: (id: string) =>
    req<AppiumServerStatus>(`/api/appium-servers/${id}/start`, { method: 'POST' }),
  stopAppiumServer: (id: string) =>
    req<AppiumServerStatus>(`/api/appium-servers/${id}/stop`, { method: 'POST' }),
  probeAppiumServer: (id: string) =>
    req<{ id: string; url: string; reachable: boolean }>(`/api/appium-servers/${id}/probe`),

  startInspectorSession: (body: {
    execution_profile_id: string;
    project_id?: string;
    device_udid?: string;
    attach_only?: boolean;
  }) =>
    req<{ session_id: string; device_udid: string; provider: string }>('/api/inspector/session', {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  closeInspectorSession: (id: string) =>
    req<void>(`/api/inspector/session/${id}`, { method: 'DELETE' }),
  inspectorSnapshot: (id: string) =>
    req<InspectorSnapshotPayload>(`/api/inspector/session/${id}/snapshot`),
  inspectorAction: (
    id: string,
    body:
      | { kind: 'tap_coordinates'; x: number; y: number }
      | { kind: 'tap_element'; strategy: LocatorStrategy; selector: string }
      | { kind: 'type_element'; strategy: LocatorStrategy; selector: string; text: string }
      | { kind: 'swipe'; direction: SwipeDirection }
      | { kind: 'press_back' }
      | { kind: 'switch_context'; context_name: string }
      | { kind: 'reset_app' }
  ) =>
    req<{ ok: boolean }>(`/api/inspector/session/${id}/action`, {
      method: 'POST',
      body: JSON.stringify(body),
    }),
  inspectorTestLocator: (id: string, strategy: LocatorStrategy, selector: string) =>
    req<{ count: number; matches: { node_id: string; text: string; xpath: string }[] }>(
      `/api/inspector/session/${id}/test-locator`,
      { method: 'POST', body: JSON.stringify({ strategy, selector }) }
    ),

  startRun: (body: {
    project_id: string;
    suite_id?: string;
    test_case_ids?: string[];
    execution_profile_id: string;
    environment_id?: string;
    device_udids: string[];
    parallel_workers: number;
  }) => req<TestRun>('/api/runs', { method: 'POST', body: JSON.stringify(body) }),
  listRuns: () => req<TestRun[]>('/api/runs'),
  getRun: (id: string) => req<TestRun>(`/api/runs/${id}`),
  abortRun: (id: string) => req<{ aborted: boolean }>(`/api/runs/${id}/abort`, { method: 'POST' }),

  cicdTemplate: (provider: 'github' | 'gitlab', suiteId: string, profileId: string) =>
    req<{ provider: string; content: string }>(
      `/api/cicd/template?provider=${provider}&suite_id=${encodeURIComponent(suiteId)}&profile_id=${encodeURIComponent(profileId)}`
    ),
};
