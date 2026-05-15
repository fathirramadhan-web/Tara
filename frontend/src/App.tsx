import { useEffect, useState } from 'react';
import {
  Crosshair,
  LayoutDashboard,
  PlayCircle,
  Settings,
  Smartphone,
  Workflow,
} from 'lucide-react';
import { api } from './api';
import { DashboardPage } from './pages/DashboardPage';
import { DevicesPage } from './pages/DevicesPage';
import { InspectorPage } from './pages/InspectorPage';
import { RunsPage } from './pages/RunsPage';
import { SettingsPage } from './pages/SettingsPage';
import { TestBuilderPage } from './pages/TestBuilderPage';
import type {
  AnalyticsSummary,
  DeviceInfo,
  DoctorReport,
  ExecutionProfile,
  LiveEvent,
  Project,
  TestRun,
} from './types';

type NavTab = 'dashboard' | 'builder' | 'inspector' | 'devices' | 'runs' | 'settings';

export function App() {
  const [tab, setTab] = useState<NavTab>('dashboard');
  const [projects, setProjects] = useState<Project[]>([]);
  const [executionProfiles, setExecutionProfiles] = useState<ExecutionProfile[]>([]);
  const [devices, setDevices] = useState<DeviceInfo[]>([]);
  const [analytics, setAnalytics] = useState<AnalyticsSummary | null>(null);
  const [doctor, setDoctor] = useState<DoctorReport | null>(null);
  const [runs, setRuns] = useState<TestRun[]>([]);
  const [selectedRunId, setSelectedRunId] = useState<string | null>(null);
  const [runningQuick, setRunningQuick] = useState(false);

  const [wsConnected, setWsConnected] = useState(false);
  const [runLogs, setRunLogs] = useState<
    { run_id: string; device_udid: string; level: string; message: string; timestamp: string }[]
  >([]);
  const [appiumLogs, setAppiumLogs] = useState<Record<string, string[]>>({});
  const [logcatLines, setLogcatLines] = useState<string[]>([]);

  useEffect(() => {
    void refreshAll();
  }, []);

  useEffect(() => {
    const proto = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const wsUrl = `${proto}//${window.location.host}/ws/events`;
    const ws = new WebSocket(wsUrl);
    ws.onopen = () => setWsConnected(true);
    ws.onclose = () => setWsConnected(false);
    ws.onmessage = (msg) => {
      try {
        const evt = JSON.parse(msg.data) as LiveEvent;
        if (evt.event === 'run_updated') {
          setRuns((prev) => {
            const exists = prev.some((r) => r.id === evt.run.id);
            if (exists) return prev.map((r) => (r.id === evt.run.id ? evt.run : r));
            return [evt.run, ...prev];
          });
          void api.analytics().then(setAnalytics).catch(() => {});
        } else if (evt.event === 'run_log') {
          setRunLogs((prev) => [
            ...prev.slice(-240),
            {
              run_id: evt.run_id,
              device_udid: evt.device_udid,
              level: evt.level,
              message: evt.message,
              timestamp: evt.timestamp,
            },
          ]);
        } else if (evt.event === 'appium_log') {
          setAppiumLogs((prev) => ({
            ...prev,
            [evt.server_id]: [...(prev[evt.server_id] ?? []).slice(-180), evt.line],
          }));
        } else if (evt.event === 'logcat_line') {
          setLogcatLines((prev) => [...prev.slice(-200), evt.line]);
        }
      } catch {
      }
    };
    return () => ws.close();
  }, []);

  async function refreshAll() {
    const [projs, profiles, devs, stats, doc, runList] = await Promise.all([
      api.listProjects(),
      api.listExecutionProfiles(),
      api.listDevices(),
      api.analytics(),
      api.doctor(),
      api.listRuns(),
    ]);
    setProjects(projs);
    setExecutionProfiles(profiles);
    setDevices(devs);
    setAnalytics(stats);
    setDoctor(doc);
    setRuns(runList);
  }

  async function handleQuickRun() {
    if (projects.length === 0) return;
    setRunningQuick(true);
    try {
      const suites = await api.listSuites(projects[0].id);
      const envs = await api.listEnvironments(projects[0].id);
      const run = await api.startRun({
        project_id: projects[0].id,
        suite_id: suites[0]?.id,
        execution_profile_id: 'profile-virtual-sim',
        environment_id: envs[0]?.id,
        device_udids: ['virtual-pixel-8'],
        parallel_workers: 2,
      });
      await refreshAll();
      setSelectedRunId(run.id);
      setTab('runs');
    } finally {
      setRunningQuick(false);
    }
  }

  const navItems: { id: NavTab; label: string; icon: React.ReactNode }[] = [
    { id: 'dashboard', label: 'Dashboard', icon: <LayoutDashboard className="h-4 w-4" /> },
    { id: 'builder', label: 'Test Builder', icon: <Workflow className="h-4 w-4" /> },
    { id: 'inspector', label: 'Element Inspector', icon: <Crosshair className="h-4 w-4" /> },
    { id: 'devices', label: 'Devices & Appium', icon: <Smartphone className="h-4 w-4" /> },
    { id: 'runs', label: 'Runs & Reports', icon: <PlayCircle className="h-4 w-4" /> },
    { id: 'settings', label: 'Doctor & CI/CD', icon: <Settings className="h-4 w-4" /> },
  ];

  return (
    <div className="flex min-h-screen bg-slate-950 text-slate-100">
      <aside className="flex w-64 shrink-0 flex-col border-r border-slate-800/80 bg-slate-900/50 p-4">
        <div className="flex items-center gap-3 px-2 py-2">
          <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-gradient-to-br from-indigo-500 to-cyan-500 text-lg font-black text-white shadow-lg shadow-indigo-500/30">
            T
          </div>
          <div>
            <div className="text-base font-bold tracking-wider text-white">TARA</div>
            <div className="text-[10px] font-medium text-slate-400">Appium Rust QA Suite</div>
          </div>
        </div>

        <nav className="mt-6 flex-1 space-y-1">
          {navItems.map((item) => (
            <button
              key={item.id}
              onClick={() => setTab(item.id)}
              className={`flex w-full items-center gap-3 rounded-xl px-3.5 py-2.5 text-sm font-medium transition ${
                tab === item.id
                  ? 'bg-indigo-600 text-white shadow-md shadow-indigo-600/25'
                  : 'text-slate-400 hover:bg-slate-800/70 hover:text-slate-100'
              }`}
            >
              {item.icon}
              {item.label}
            </button>
          ))}
        </nav>

        <div className="rounded-xl border border-slate-800 bg-slate-950/70 p-3 text-xs">
          <div className="flex items-center justify-between">
            <span className="text-slate-400">WebSocket</span>
            <span
              className={`inline-flex items-center gap-1.5 font-semibold ${
                wsConnected ? 'text-emerald-400' : 'text-amber-400'
              }`}
            >
              <span
                className={`h-2 w-2 rounded-full ${
                  wsConnected ? 'bg-emerald-400' : 'bg-amber-400'
                }`}
              />
              {wsConnected ? 'Live' : 'Connecting'}
            </span>
          </div>
          <div className="mt-1.5 text-[11px] text-slate-500">
            Test Android Releases Automatically
          </div>
        </div>
      </aside>

      <main className="min-w-0 flex-1 overflow-auto p-6">
        {tab === 'dashboard' && (
          <DashboardPage
            analytics={analytics}
            doctor={doctor}
            runningQuick={runningQuick}
            onQuickRun={handleQuickRun}
            onOpenRun={(id) => {
              setSelectedRunId(id);
              setTab('runs');
            }}
            onNavigate={(t) => setTab(t as NavTab)}
          />
        )}
        {tab === 'builder' && (
          <TestBuilderPage
            projects={projects}
            executionProfiles={executionProfiles}
            devices={devices}
            onReloadProjects={async () => setProjects(await api.listProjects())}
            onRunStarted={async (runId) => {
              setRuns(await api.listRuns());
              setSelectedRunId(runId);
              setTab('runs');
            }}
          />
        )}
        {tab === 'inspector' && (
          <InspectorPage
            projects={projects}
            executionProfiles={executionProfiles}
            devices={devices}
          />
        )}
        {tab === 'devices' && (
          <DevicesPage
            devices={devices}
            onRefreshDevices={async () => setDevices(await api.listDevices())}
            appiumLogs={appiumLogs}
            logcatLines={logcatLines}
          />
        )}
        {tab === 'runs' && (
          <RunsPage
            projects={projects}
            executionProfiles={executionProfiles}
            devices={devices}
            selectedRunId={selectedRunId}
            onSelectRunId={setSelectedRunId}
            runs={runs}
            onRefreshRuns={async () => setRuns(await api.listRuns())}
            runLogs={runLogs}
          />
        )}
        {tab === 'settings' && (
          <SettingsPage
            doctor={doctor}
            executionProfiles={executionProfiles}
            onRefreshDoctor={async () => setDoctor(await api.doctor())}
            onRefreshProfiles={async () => setExecutionProfiles(await api.listExecutionProfiles())}
          />
        )}
      </main>
    </div>
  );
}

export default App;
