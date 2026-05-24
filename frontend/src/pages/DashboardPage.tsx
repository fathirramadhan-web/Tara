import { useEffect, useMemo, useState } from 'react';
import {
  Activity,
  AlertTriangle,
  ArrowRight,
  BatteryCharging,
  CheckCircle2,
  Clock,
  Cpu,
  Crosshair,
  FolderKanban,
  Layers,
  Play,
  RefreshCw,
  ShieldCheck,
  Smartphone,
  Terminal,
  Workflow,
  XCircle,
  Zap,
} from 'lucide-react';
import { TaraLogo } from '../components/TaraLogo';
import type { AnalyticsSummary, DeviceInfo, DoctorReport, Project, RunStatus, TestRun } from '../types';

export interface QuickRunOptions {
  projectId?: string;
  deviceUdid?: string;
}

interface Props {
  analytics: AnalyticsSummary | null;
  doctor: DoctorReport | null;
  projects: Project[];
  devices: DeviceInfo[];
  runs: TestRun[];
  wsConnected: boolean;
  onQuickRun: (opts?: QuickRunOptions) => void;
  onRefresh: () => void;
  onOpenRun: (runId: string) => void;
  onNavigate: (tab: string) => void;
  runningQuick: boolean;
}

type RunFilter = 'all' | 'passed' | 'attention';

const RUN_BADGE_MAP: Record<RunStatus, string> = {
  passed: 'border-emerald-500/30 bg-emerald-500/15 text-emerald-300',
  running: 'border-cyan-500/30 bg-cyan-500/15 text-cyan-300',
  queued: 'border-slate-600/40 bg-slate-700/30 text-slate-300',
  partial: 'border-amber-500/30 bg-amber-500/15 text-amber-300',
  failed: 'border-rose-500/30 bg-rose-500/15 text-rose-300',
  aborted: 'border-rose-500/30 bg-rose-500/15 text-rose-300',
};

function formatDuration(ms: number): string {
  if (ms >= 1000) return `${(ms / 1000).toFixed(2)}s`;
  return `${ms} ms`;
}

function formatShortTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return date.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
}

export function DashboardPage({
  analytics,
  doctor,
  projects,
  devices,
  runs,
  wsConnected,
  onQuickRun,
  onRefresh,
  onOpenRun,
  onNavigate,
  runningQuick,
}: Props) {
  const [selectedProjectId, setSelectedProjectId] = useState<string>('');
  const [selectedDeviceUdid, setSelectedDeviceUdid] = useState<string>('');
  const [runFilter, setRunFilter] = useState<RunFilter>('all');
  const [syncing, setSyncing] = useState(false);

  const onlineDevices = useMemo(
    () => devices.filter((d) => d.state === 'device'),
    [devices]
  );
  const adbDevices = useMemo(
    () => onlineDevices.filter((d) => !d.is_virtual),
    [onlineDevices]
  );

  useEffect(() => {
    if (projects.length > 0 && !projects.some((p) => p.id === selectedProjectId)) {
      setSelectedProjectId(projects[0].id);
    }
  }, [projects, selectedProjectId]);

  useEffect(() => {
    if (onlineDevices.length > 0 && !onlineDevices.some((d) => d.udid === selectedDeviceUdid)) {
      const preferred = adbDevices[0] ?? onlineDevices[0];
      setSelectedDeviceUdid(preferred.udid);
    }
  }, [onlineDevices, adbDevices, selectedDeviceUdid]);

  const effectiveRuns = runs.length > 0 ? runs : (analytics?.recent_runs ?? []);
  const filteredRuns = useMemo(() => {
    if (runFilter === 'passed') return effectiveRuns.filter((r) => r.status === 'passed');
    if (runFilter === 'attention') {
      return effectiveRuns.filter((r) => r.status === 'failed' || r.status === 'partial' || r.status === 'aborted');
    }
    return effectiveRuns;
  }, [effectiveRuns, runFilter]);

  const activeJobsCount = useMemo(
    () => effectiveRuns.filter((r) => r.status === 'running' || r.status === 'queued').length,
    [effectiveRuns]
  );

  const passRate = analytics ? analytics.pass_rate_percent : 0;
  const totalCasesExecuted = useMemo(
    () => effectiveRuns.reduce((sum, r) => sum + r.total_cases, 0),
    [effectiveRuns]
  );
  const totalCasesPassed = useMemo(
    () => effectiveRuns.reduce((sum, r) => sum + r.passed_cases, 0),
    [effectiveRuns]
  );

  const selectedDevice = onlineDevices.find((d) => d.udid === selectedDeviceUdid);
  const targetEngineLabel = selectedDevice && !selectedDevice.is_virtual ? 'Local Appium 2' : 'Virtual Sim';

  const doctorChecks = doctor?.checks ?? [];
  const passedChecks = doctorChecks.filter((c) => c.ok).length;

  function triggerSync() {
    setSyncing(true);
    onRefresh();
    window.setTimeout(() => setSyncing(false), 550);
  }

  return (
    <div className="space-y-6">
      <section className="tara-grid-bg relative overflow-hidden rounded-3xl border border-indigo-500/25 bg-slate-900/90 p-6 shadow-2xl shadow-indigo-950/30 md:p-7">
        <div className="pointer-events-none absolute -top-24 -right-24 h-72 w-72 rounded-full bg-cyan-500/12 blur-3xl" />
        <div className="pointer-events-none absolute -bottom-28 -left-24 h-72 w-72 rounded-full bg-indigo-500/15 blur-3xl" />

        <div className="relative grid grid-cols-1 gap-7 lg:grid-cols-12 lg:items-center">
          <div className="space-y-4 lg:col-span-7">
            <div className="flex flex-wrap items-center gap-2">
              <span className="inline-flex items-center gap-1.5 rounded-full border border-cyan-400/30 bg-cyan-500/10 px-2.5 py-1 text-[11px] font-semibold text-cyan-200">
                <ShieldCheck className="h-3.5 w-3.5 text-cyan-300" />
                TARA — Test Android Releases Automatically
              </span>
              <span
                className={`inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-[11px] font-semibold ${
                  wsConnected
                    ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-300'
                    : 'border-amber-500/30 bg-amber-500/10 text-amber-300'
                }`}
              >
                <span className={`h-1.5 w-1.5 rounded-full ${wsConnected ? 'animate-pulse bg-emerald-400' : 'bg-amber-400'}`} />
                {wsConnected ? 'Stream Live' : 'Connecting'}
              </span>
              <button
                onClick={triggerSync}
                className="inline-flex items-center gap-1 rounded-full border border-slate-700/80 bg-slate-800/70 px-2.5 py-1 text-[11px] font-medium text-slate-300 transition hover:border-slate-600 hover:text-white"
              >
                <RefreshCw className={`h-3 w-3 ${syncing ? 'animate-spin text-cyan-300' : ''}`} />
                Sync
              </button>
            </div>

            <div className="flex items-start gap-4">
              <div className="hidden shrink-0 rounded-2xl border border-slate-700/60 bg-slate-950/80 p-2 shadow-xl shadow-cyan-950/30 sm:block">
                <TaraLogo size={60} />
              </div>
              <div>
                <h1 className="text-2xl font-extrabold tracking-tight text-white sm:text-3xl">
                  Rust-Powered{' '}
                  <span className="bg-gradient-to-r from-cyan-300 via-indigo-300 to-emerald-300 bg-clip-text text-transparent">
                    Appium Automation
                  </span>{' '}
                  Command Center
                </h1>
                <p className="mt-2 max-w-2xl text-sm leading-relaxed text-slate-300">
                  Orchestrate Android Native, Hybrid, and WebView test suites across local Appium 2 servers,
                  ADB emulators, cloud grids, or the built-in Virtual Android Simulator.
                </p>
              </div>
            </div>

            <div className="flex flex-wrap items-center gap-2 pt-1">
              <PulseChip
                icon={<FolderKanban className="h-3.5 w-3.5 text-indigo-400" />}
                label="Projects"
                value={`${analytics?.total_projects ?? projects.length}`}
              />
              <PulseChip
                icon={<Smartphone className="h-3.5 w-3.5 text-cyan-400" />}
                label="ADB"
                value={`${adbDevices.length} online`}
              />
              <PulseChip
                icon={<Zap className="h-3.5 w-3.5 text-amber-400" />}
                label="Active"
                value={`${activeJobsCount}`}
              />
              <PulseChip
                icon={<ShieldCheck className="h-3.5 w-3.5 text-emerald-400" />}
                label="Engine"
                value={doctor?.ready_for_local_appium ? 'Appium + ADB' : 'Virtual Sim'}
              />
            </div>
          </div>

          <div className="lg:col-span-5">
            <div className="rounded-2xl border border-slate-700/70 bg-slate-950/80 p-4 shadow-xl backdrop-blur-md">
              <div className="mb-3 flex items-center justify-between">
                <div className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-slate-300">
                  <Terminal className="h-3.5 w-3.5 text-cyan-400" />
                  Quick Launch Console
                </div>
                <span className="rounded-md border border-indigo-500/30 bg-indigo-500/15 px-2 py-0.5 font-mono text-[11px] font-medium text-indigo-300">
                  {targetEngineLabel}
                </span>
              </div>

              <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
                <label className="block min-w-0">
                  <span className="mb-1 block text-[11px] font-medium text-slate-400">Workspace Project</span>
                  <select
                    value={selectedProjectId}
                    onChange={(e) => setSelectedProjectId(e.target.value)}
                    className="h-10 w-full truncate rounded-xl border border-slate-700/80 bg-slate-900 px-3 text-xs font-medium text-slate-100 outline-none transition focus:border-cyan-500"
                  >
                    {projects.length === 0 ? (
                      <option value="">No project found</option>
                    ) : (
                      projects.map((p) => (
                        <option key={p.id} value={p.id}>
                          {p.name}
                        </option>
                      ))
                    )}
                  </select>
                </label>

                <label className="block min-w-0">
                  <span className="mb-1 block text-[11px] font-medium text-slate-400">Target Device</span>
                  <select
                    value={selectedDeviceUdid}
                    onChange={(e) => setSelectedDeviceUdid(e.target.value)}
                    className="h-10 w-full truncate rounded-xl border border-slate-700/80 bg-slate-900 px-3 text-xs font-medium text-slate-100 outline-none transition focus:border-cyan-500"
                  >
                    {onlineDevices.length === 0 ? (
                      <option value="virtual-pixel-8">virtual-pixel-8 (Sim)</option>
                    ) : (
                      onlineDevices.map((d) => (
                        <option key={d.udid} value={d.udid}>
                          {d.is_virtual ? `${d.model} (Sim)` : `${d.model} (${d.udid})`}
                        </option>
                      ))
                    )}
                  </select>
                </label>
              </div>

              <div className="mt-3.5 flex flex-col gap-2">
                <button
                  onClick={() =>
                    onQuickRun({
                      projectId: selectedProjectId || undefined,
                      deviceUdid: selectedDeviceUdid || 'virtual-pixel-8',
                    })
                  }
                  disabled={runningQuick || projects.length === 0}
                  className="inline-flex w-full items-center justify-center gap-2 rounded-xl bg-gradient-to-r from-indigo-600 to-cyan-600 px-4 py-2.5 text-sm font-semibold text-white shadow-lg shadow-indigo-600/25 transition hover:from-indigo-500 hover:to-cyan-500 disabled:opacity-50"
                >
                  <Play className="h-4 w-4 fill-current" />
                  {runningQuick ? 'Launching Automation Run...' : 'Run Suite on Target'}
                </button>

                <div className="grid grid-cols-2 gap-2">
                  <button
                    onClick={() => onNavigate('inspector')}
                    className="inline-flex items-center justify-center gap-1.5 rounded-xl border border-slate-700/80 bg-slate-900/90 px-3 py-2 text-xs font-medium text-slate-200 transition hover:border-cyan-500/40 hover:bg-slate-800"
                  >
                    <Crosshair className="h-3.5 w-3.5 text-cyan-400" />
                    Live Inspector
                  </button>
                  <button
                    onClick={() => onNavigate('builder')}
                    className="inline-flex items-center justify-center gap-1.5 rounded-xl border border-slate-700/80 bg-slate-900/90 px-3 py-2 text-xs font-medium text-slate-200 transition hover:border-indigo-500/40 hover:bg-slate-800"
                  >
                    <Workflow className="h-3.5 w-3.5 text-indigo-400" />
                    Test Builder
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>

      <section className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
        <PassRateKpiCard
          passRate={passRate}
          totalRuns={analytics?.total_runs ?? effectiveRuns.length}
          passedCases={totalCasesPassed}
          totalCases={totalCasesExecuted}
          loading={!analytics}
        />

        <DurationKpiCard
          avgDurationMs={analytics?.avg_duration_ms ?? 0}
          runs={effectiveRuns}
          loading={!analytics}
        />

        <div className="rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5 transition hover:border-indigo-500/40">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-wider text-slate-400">Automation Assets</span>
            <div className="rounded-lg bg-indigo-500/15 p-2 text-indigo-400">
              <Layers className="h-4 w-4" />
            </div>
          </div>
          <div className="mt-3 flex items-baseline gap-2">
            <span className="text-3xl font-bold text-white">
              {analytics ? analytics.total_cases : '--'}
            </span>
            <span className="text-xs font-medium text-slate-400">Test Cases</span>
          </div>
          <div className="mt-3 grid grid-cols-3 gap-1.5">
            <span className="truncate rounded-md border border-slate-700/70 bg-slate-950/70 px-2 py-1 text-center text-[11px] text-slate-300">
              {analytics?.total_projects ?? projects.length} Projects
            </span>
            <span className="truncate rounded-md border border-slate-700/70 bg-slate-950/70 px-2 py-1 text-center text-[11px] text-slate-300">
              {analytics?.total_suites ?? 0} Suites
            </span>
            <span className="truncate rounded-md border border-slate-700/70 bg-slate-950/70 px-2 py-1 text-center text-[11px] text-slate-300">
              {analytics?.total_locators ?? 0} Locators
            </span>
          </div>
        </div>

        <div className="rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5 transition hover:border-cyan-500/40">
          <div className="flex items-center justify-between">
            <span className="text-xs font-semibold uppercase tracking-wider text-slate-400">Fleet & Engine</span>
            <div className="rounded-lg bg-cyan-500/15 p-2 text-cyan-400">
              <Activity className="h-4 w-4" />
            </div>
          </div>
          <div className="mt-3 flex items-baseline gap-2">
            <span className="text-3xl font-bold text-white">{onlineDevices.length}</span>
            <span className="text-xs font-medium text-slate-400">
              {onlineDevices.length === 1 ? 'Active Target' : 'Active Targets'}
            </span>
          </div>
          <div className="mt-3 flex items-center justify-between text-xs">
            <span className={doctor?.ready_for_local_appium ? 'font-medium text-emerald-400' : 'text-amber-300'}>
              {doctor
                ? doctor.ready_for_local_appium
                  ? `${passedChecks}/${doctorChecks.length} checks ready`
                  : `${adbDevices.length} ADB • Sim fallback`
                : 'Checking engine...'}
            </span>
            <button
              onClick={() => onNavigate('devices')}
              className="inline-flex items-center gap-1 font-medium text-cyan-400 hover:text-cyan-300"
            >
              Fleet
              <ArrowRight className="h-3 w-3" />
            </button>
          </div>
        </div>
      </section>

      <section className="grid grid-cols-1 gap-6 xl:grid-cols-12">
        <div className="space-y-5 rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5 xl:col-span-8">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <h2 className="text-base font-semibold text-white">Execution Velocity & Run History</h2>
              <p className="text-xs text-slate-400">
                Click any bar or execution row to inspect step snapshots and exported reports
              </p>
            </div>
            <div className="flex items-center gap-2">
              <div className="inline-flex rounded-xl border border-slate-800 bg-slate-950/80 p-1 text-xs">
                {(['all', 'passed', 'attention'] as const).map((tabKey) => (
                  <button
                    key={tabKey}
                    onClick={() => setRunFilter(tabKey)}
                    className={`rounded-lg px-2.5 py-1 font-medium capitalize transition ${
                      runFilter === tabKey
                        ? 'bg-indigo-600 text-white shadow'
                        : 'text-slate-400 hover:text-slate-200'
                    }`}
                  >
                    {tabKey === 'attention' ? 'Failed / Partial' : tabKey}
                  </button>
                ))}
              </div>
              <button
                onClick={() => onNavigate('runs')}
                className="inline-flex items-center gap-1 rounded-xl border border-slate-700/80 bg-slate-800/70 px-3 py-1.5 text-xs font-medium text-indigo-300 transition hover:bg-slate-800 hover:text-indigo-200"
              >
                All Runs
                <ArrowRight className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>

          <ExecutionTimelineChart runs={effectiveRuns} onOpenRun={onOpenRun} />

          {filteredRuns.length === 0 ? (
            <div className="flex h-40 flex-col items-center justify-center rounded-xl border border-dashed border-slate-800 text-center text-sm text-slate-400">
              <span>No execution runs match the selected filter.</span>
              <span className="mt-1 text-xs text-slate-500">
                Launch a run from the Quick Launch Console above to see real-time results.
              </span>
            </div>
          ) : (
            <div className="space-y-2.5">
              {filteredRuns.slice(0, 6).map((run) => (
                <RunTrendRow key={run.id} run={run} onClick={() => onOpenRun(run.id)} />
              ))}
            </div>
          )}
        </div>

        <div className="space-y-5 xl:col-span-4">
          <div className="rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5">
            <div className="mb-3.5 flex items-center justify-between">
              <h2 className="text-sm font-semibold uppercase tracking-wider text-slate-200">Connected Targets</h2>
              <button
                onClick={() => onNavigate('devices')}
                className="text-xs font-medium text-cyan-400 hover:text-cyan-300"
              >
                Manage →
              </button>
            </div>

            {devices.length === 0 ? (
              <div className="rounded-xl border border-dashed border-slate-800 p-4 text-center text-xs text-slate-400">
                No devices discovered yet.
              </div>
            ) : (
              <div className="space-y-2.5">
                {devices.slice(0, 4).map((dev) => (
                  <div
                    key={dev.udid}
                    className="flex items-center justify-between gap-3 rounded-xl border border-slate-800 bg-slate-950/70 p-3"
                  >
                    <div className="flex min-w-0 items-center gap-2.5">
                      <div
                        className={`rounded-lg p-2 ${
                          dev.is_virtual ? 'bg-indigo-500/15 text-indigo-400' : 'bg-cyan-500/15 text-cyan-400'
                        }`}
                      >
                        {dev.is_virtual ? <Cpu className="h-4 w-4" /> : <Smartphone className="h-4 w-4" />}
                      </div>
                      <div className="min-w-0">
                        <div className="flex items-center gap-1.5">
                          <span
                            className={`h-2 w-2 shrink-0 rounded-full ${
                              dev.state === 'device' ? 'bg-emerald-400' : 'bg-amber-400'
                            }`}
                          />
                          <span className="truncate text-xs font-semibold text-white">{dev.model}</span>
                        </div>
                        <div className="mt-0.5 flex flex-wrap items-center gap-x-2 font-mono text-[11px] text-slate-400">
                          <span className="truncate">{dev.udid}</span>
                          <span>• A{dev.android_version}</span>
                          {typeof dev.battery_level === 'number' && (
                            <span className="inline-flex items-center gap-0.5 text-emerald-400/90">
                              <BatteryCharging className="h-3 w-3" />
                              {dev.battery_level}%
                            </span>
                          )}
                        </div>
                      </div>
                    </div>

                    <button
                      onClick={() => onNavigate('inspector')}
                      className="shrink-0 rounded-lg border border-slate-700/80 bg-slate-900 px-2.5 py-1 text-[11px] font-medium text-slate-200 transition hover:border-cyan-500/40 hover:text-cyan-300"
                    >
                      Inspect
                    </button>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5">
            <div className="mb-3.5 flex items-center justify-between">
              <h2 className="text-sm font-semibold uppercase tracking-wider text-slate-200">Toolchain Health</h2>
              <button
                onClick={() => onNavigate('settings')}
                className="text-xs font-medium text-indigo-400 hover:text-indigo-300"
              >
                Doctor →
              </button>
            </div>

            {doctorChecks.length === 0 ? (
              <div className="text-xs text-slate-400">Running toolchain diagnostics...</div>
            ) : (
              <div className="grid grid-cols-2 gap-2">
                {doctorChecks.map((chk) => (
                  <div
                    key={chk.name}
                    title={chk.version_or_path || chk.hint}
                    className={`rounded-xl border px-2.5 py-2 ${
                      chk.ok
                        ? 'border-emerald-500/20 bg-emerald-500/5'
                        : 'border-amber-500/25 bg-amber-500/5'
                    }`}
                  >
                    <div className="flex items-center justify-between gap-1">
                      <span className="truncate text-xs font-semibold text-slate-200">{chk.name}</span>
                      {chk.ok ? (
                        <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-emerald-400" />
                      ) : (
                        <AlertTriangle className="h-3.5 w-3.5 shrink-0 text-amber-400" />
                      )}
                    </div>
                    <div className="mt-0.5 truncate font-mono text-[10px] text-slate-400">
                      {chk.ok ? chk.version_or_path : chk.hint}
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          <div className="rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5">
            <h2 className="mb-3.5 text-sm font-semibold uppercase tracking-wider text-slate-200">
              Stability & Flaky Watch
            </h2>
            {!analytics || analytics.flaky_cases.length === 0 ? (
              <div className="flex flex-col items-center justify-center rounded-xl border border-dashed border-emerald-500/25 bg-emerald-500/5 px-4 py-6 text-center">
                <CheckCircle2 className="mb-2 h-7 w-7 text-emerald-400" />
                <div className="text-sm font-semibold text-emerald-200">All Clear</div>
                <div className="mt-0.5 text-xs text-slate-400">
                  Zero flaky or recurring failures detected across recent executions.
                </div>
              </div>
            ) : (
              <div className="space-y-2.5">
                {analytics.flaky_cases.slice(0, 5).map((fc) => {
                  const failPct = Math.round((fc.failures / fc.total_executions) * 100);
                  return (
                    <div
                      key={fc.test_case_name}
                      className="rounded-xl border border-slate-800 bg-slate-950/70 p-3"
                    >
                      <div className="flex items-center justify-between gap-2">
                        <div className="truncate text-xs font-semibold text-slate-200">
                          {fc.test_case_name}
                        </div>
                        <span className="inline-flex shrink-0 items-center gap-1 rounded-full bg-rose-500/15 px-2 py-0.5 text-[11px] font-semibold text-rose-300">
                          <XCircle className="h-3 w-3" />
                          {failPct}%
                        </span>
                      </div>
                      <div className="mt-1.5 flex items-center justify-between text-[11px] text-slate-400">
                        <span>{fc.failures} failed of {fc.total_executions} runs</span>
                      </div>
                      <div className="mt-1.5 h-1.5 w-full overflow-hidden rounded-full bg-slate-800">
                        <div className="h-full rounded-full bg-rose-500" style={{ width: `${failPct}%` }} />
                      </div>
                    </div>
                  );
                })}
              </div>
            )}
          </div>
        </div>
      </section>
    </div>
  );
}

function PulseChip({ icon, label, value }: { icon: React.ReactNode; label: string; value: string }) {
  return (
    <div className="inline-flex items-center gap-1.5 rounded-xl border border-slate-700/60 bg-slate-950/65 px-2.5 py-1 text-[11px]">
      {icon}
      <span className="text-slate-400">{label}</span>
      <span className="font-semibold text-white">{value}</span>
    </div>
  );
}

function PassRateKpiCard({
  passRate,
  totalRuns,
  passedCases,
  totalCases,
  loading,
}: {
  passRate: number;
  totalRuns: number;
  passedCases: number;
  totalCases: number;
  loading: boolean;
}) {
  const radius = 24;
  const circumference = 2 * Math.PI * radius;
  const clamped = Math.max(0, Math.min(100, passRate));
  const offset = circumference - (clamped / 100) * circumference;
  const strokeColor = passRate >= 80 ? '#10b981' : passRate >= 50 ? '#f59e0b' : '#f43f5e';
  const badgeIcon =
    passRate >= 80 ? (
      <CheckCircle2 className="absolute h-4 w-4 text-emerald-400" />
    ) : passRate >= 50 ? (
      <AlertTriangle className="absolute h-4 w-4 text-amber-400" />
    ) : (
      <Activity className="absolute h-4 w-4 text-rose-400" />
    );

  return (
    <div className="rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5 transition hover:border-emerald-500/40">
      <div className="flex items-center justify-between">
        <div>
          <div className="text-xs font-semibold uppercase tracking-wider text-slate-400">Overall Pass Rate</div>
          <div className="mt-2.5 text-3xl font-bold text-white">
            {loading ? '--' : `${passRate.toFixed(1)}%`}
          </div>
          <div className="mt-2 text-xs text-slate-400">
            {loading
              ? 'Loading metrics...'
              : totalCases > 0
                ? `${passedCases}/${totalCases} cases across ${totalRuns} runs`
                : `${totalRuns} total runs recorded`}
          </div>
        </div>
        <div className="relative flex h-16 w-16 shrink-0 items-center justify-center">
          <svg className="h-16 w-16 -rotate-90" viewBox="0 0 60 60">
            <circle cx="30" cy="30" r={radius} stroke="#1e293b" strokeWidth="6" fill="none" />
            <circle
              cx="30"
              cy="30"
              r={radius}
              stroke={strokeColor}
              strokeWidth="6"
              strokeLinecap="round"
              strokeDasharray={circumference}
              strokeDashoffset={loading ? circumference : offset}
              fill="none"
            />
          </svg>
          {badgeIcon}
        </div>
      </div>
    </div>
  );
}

function DurationKpiCard({
  avgDurationMs,
  runs,
  loading,
}: {
  avgDurationMs: number;
  runs: TestRun[];
  loading: boolean;
}) {
  const recentDurations = useMemo(
    () =>
      runs
        .slice(0, 10)
        .reverse()
        .map((r) => Math.max(1, r.duration_ms)),
    [runs]
  );
  const maxDur = Math.max(...recentDurations, 1);

  return (
    <div className="rounded-2xl border border-slate-800/90 bg-slate-900/75 p-5 transition hover:border-amber-500/40">
      <div className="flex items-center justify-between">
        <span className="text-xs font-semibold uppercase tracking-wider text-slate-400">Avg Run Duration</span>
        <div className="rounded-lg bg-amber-500/15 p-2 text-amber-400">
          <Clock className="h-4 w-4" />
        </div>
      </div>
      <div className="mt-2.5 flex items-baseline gap-2">
        <span className="text-3xl font-bold text-white">
          {loading ? '--' : formatDuration(avgDurationMs)}
        </span>
        {!loading && avgDurationMs >= 1000 && (
          <span className="font-mono text-[11px] text-slate-400">{avgDurationMs}ms</span>
        )}
      </div>
      <div className="mt-3 flex h-6 items-end gap-1">
        {recentDurations.length === 0 ? (
          <span className="text-xs text-slate-400">Async Tokio parallel runner</span>
        ) : (
          recentDurations.map((d, i) => (
            <div
              key={`${i}-${d}`}
              title={`${formatDuration(d)}`}
              className="flex-1 rounded-t bg-gradient-to-t from-amber-500/50 to-amber-300/80 transition-all"
              style={{ height: `${Math.max(18, Math.round((d / maxDur) * 100))}%` }}
            />
          ))
        )}
      </div>
    </div>
  );
}

function ExecutionTimelineChart({ runs, onOpenRun }: { runs: TestRun[]; onOpenRun: (id: string) => void }) {
  const chartRuns = useMemo(() => runs.slice(0, 12).reverse(), [runs]);

  if (chartRuns.length === 0) {
    return (
      <div className="flex h-36 items-center justify-center rounded-xl border border-slate-800 bg-slate-950/60 text-xs text-slate-500">
        Execution timeline chart will populate once runs complete.
      </div>
    );
  }

  return (
    <div className="rounded-xl border border-slate-800 bg-slate-950/70 p-4">
      <div className="mb-3 flex items-center justify-between text-[11px] text-slate-400">
        <span>Latest {chartRuns.length} Runs (Pass vs Fail Breakdown)</span>
        <div className="flex items-center gap-3">
          <span className="inline-flex items-center gap-1.5">
            <span className="h-2 w-2 rounded-sm bg-emerald-400" />
            Passed
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="h-2 w-2 rounded-sm bg-rose-500" />
            Failed
          </span>
        </div>
      </div>

      <div className="grid h-32 grid-cols-12 items-end gap-2 border-b border-slate-800/80 pb-2">
        {chartRuns.map((r) => {
          const total = Math.max(1, r.total_cases);
          const passPct = Math.round((r.passed_cases / total) * 100);
          const failPct = Math.max(0, 100 - passPct);
          return (
            <button
              key={r.id}
              onClick={() => onOpenRun(r.id)}
              title={`Run ${r.id.slice(0, 8)} • ${r.passed_cases}/${r.total_cases} passed • ${formatDuration(r.duration_ms)}`}
              className="group flex h-full flex-col items-center justify-end gap-1 focus:outline-none"
            >
              <div className="flex h-24 w-full max-w-[26px] flex-col justify-end overflow-hidden rounded-md bg-slate-800/70 p-0.5 transition group-hover:ring-2 group-hover:ring-cyan-400/50">
                {failPct > 0 && (
                  <div
                    className="w-full rounded-t-sm bg-rose-500/90 transition-all"
                    style={{ height: `${failPct}%` }}
                  />
                )}
                {passPct > 0 && (
                  <div
                    className="w-full rounded-b-sm bg-emerald-400/90 transition-all"
                    style={{ height: `${passPct}%` }}
                  />
                )}
              </div>
              <span className="font-mono text-[10px] text-slate-500 group-hover:text-cyan-300">
                {r.id.slice(0, 4)}
              </span>
            </button>
          );
        })}
      </div>
    </div>
  );
}

function RunTrendRow({ run, onClick }: { run: TestRun; onClick: () => void }) {
  const pct = run.total_cases > 0 ? Math.round((run.passed_cases / run.total_cases) * 100) : 0;
  const badgeColor = RUN_BADGE_MAP[run.status] ?? RUN_BADGE_MAP.queued;

  return (
    <button
      onClick={onClick}
      className="group w-full rounded-xl border border-slate-800/90 bg-slate-950/65 p-3.5 text-left transition hover:border-indigo-500/40 hover:bg-slate-900/90"
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2.5">
          <span className={`rounded-full border px-2.5 py-0.5 text-[11px] font-semibold uppercase ${badgeColor}`}>
            {run.status}
          </span>
          <span className="rounded bg-slate-800/90 px-2 py-0.5 font-mono text-xs text-cyan-300">
            #{run.id.slice(0, 8)}
          </span>
          <span className="text-xs text-slate-300">
            {run.device_udids.join(', ')}
          </span>
          <span className="rounded-md border border-slate-800 bg-slate-900 px-1.5 py-0.5 text-[10px] font-medium uppercase text-slate-400">
            {run.trigger}
          </span>
        </div>

        <div className="flex items-center gap-3 text-xs text-slate-400">
          <span>
            <strong className="text-slate-200">{run.passed_cases}</strong>/{run.total_cases} passed
          </span>
          <span className="font-mono text-slate-300">{formatDuration(run.duration_ms)}</span>
          <span className="hidden text-[11px] text-slate-500 sm:inline">{formatShortTime(run.started_at)}</span>
          <ArrowRight className="h-3.5 w-3.5 text-slate-500 transition group-hover:translate-x-0.5 group-hover:text-cyan-300" />
        </div>
      </div>

      <div className="mt-2.5 h-1.5 w-full overflow-hidden rounded-full bg-slate-800">
        <div
          className={`h-full rounded-full transition-all ${run.failed_cases > 0 ? 'bg-amber-500' : 'bg-emerald-500'}`}
          style={{ width: `${pct}%` }}
        />
      </div>
    </button>
  );
}
