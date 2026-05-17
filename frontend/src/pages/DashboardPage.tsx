import { Activity, CheckCircle2, Clock, Layers, Play, ShieldCheck, Smartphone, XCircle } from 'lucide-react';
import type { AnalyticsSummary, DoctorReport, TestRun } from '../types';

interface Props {
  analytics: AnalyticsSummary | null;
  doctor: DoctorReport | null;
  onQuickRun: () => void;
  onOpenRun: (runId: string) => void;
  onNavigate: (tab: string) => void;
  runningQuick: boolean;
}

export function DashboardPage({
  analytics,
  doctor,
  onQuickRun,
  onOpenRun,
  onNavigate,
  runningQuick,
}: Props) {
  const passRate = analytics ? analytics.pass_rate_percent : 0;
  const recentRuns = analytics?.recent_runs ?? [];

  return (
    <div className="space-y-6">
      <div className="rounded-2xl border border-indigo-500/30 bg-gradient-to-br from-slate-900 via-slate-900 to-indigo-950/50 p-6 shadow-xl">
        <div className="flex flex-col gap-4 md:flex-row md:items-center md:justify-between">
          <div>
            <div className="inline-flex items-center gap-2 rounded-full border border-indigo-400/30 bg-indigo-500/10 px-3 py-1 text-xs font-medium text-indigo-300">
              <ShieldCheck className="h-3.5 w-3.5" />
              TARA — Test Android Releases Automatically
            </div>
            <h1 className="mt-3 text-2xl font-bold tracking-tight text-white">
              Rust-Powered Appium Automation Command Center
            </h1>
            <p className="mt-1 max-w-2xl text-sm text-slate-300">
              Orchestrate Android Native, Hybrid, and WebView tests across local Appium 2 servers,
              ADB devices, cloud device farms, or the built-in Virtual Android Simulator.
            </p>
          </div>
          <div className="flex flex-wrap items-center gap-3">
            <button
              onClick={() => onNavigate('inspector')}
              className="inline-flex items-center gap-2 rounded-xl border border-slate-700 bg-slate-800/80 px-4 py-2.5 text-sm font-medium text-slate-200 transition hover:bg-slate-700"
            >
              <Smartphone className="h-4 w-4 text-cyan-400" />
              Open Inspector
            </button>
            <button
              onClick={onQuickRun}
              disabled={runningQuick}
              className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-5 py-2.5 text-sm font-semibold text-white shadow-lg shadow-indigo-600/25 transition hover:bg-indigo-500 disabled:opacity-50"
            >
              <Play className="h-4 w-4" />
              {runningQuick ? 'Running Smoke Suite...' : 'Run Demo Smoke Suite'}
            </button>
          </div>
        </div>
      </div>

      <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
        <StatCard
          label="Overall Pass Rate"
          value={analytics ? `${passRate.toFixed(1)}%` : '--'}
          sub={analytics ? `${analytics.total_runs} total runs recorded` : 'Loading metrics...'}
          icon={<CheckCircle2 className="h-5 w-5 text-emerald-400" />}
        />
        <StatCard
          label="Test Assets"
          value={analytics ? `${analytics.total_cases} Cases` : '--'}
          sub={
            analytics
              ? `${analytics.total_suites} suites • ${analytics.total_locators} shared locators`
              : 'Loading workspace assets...'
          }
          icon={<Layers className="h-5 w-5 text-indigo-400" />}
        />
        <StatCard
          label="Avg Run Duration"
          value={analytics ? `${analytics.avg_duration_ms} ms` : '--'}
          sub="Async Tokio parallel runner"
          icon={<Clock className="h-5 w-5 text-amber-400" />}
        />
        <StatCard
          label="Engine Readiness"
          value={
            doctor
              ? doctor.ready_for_local_appium
                ? 'Appium + Sim'
                : 'Simulator Ready'
              : '--'
          }
          sub={
            doctor?.ready_for_local_appium
              ? 'Local Appium 2 & ADB active'
              : 'Configure Appium/ADB in Settings'
          }
          icon={<Activity className="h-5 w-5 text-cyan-400" />}
        />
      </div>

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
        <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 lg:col-span-2">
          <div className="mb-4 flex items-center justify-between">
            <h2 className="text-base font-semibold text-white">Recent Execution Trend</h2>
            <button
              onClick={() => onNavigate('runs')}
              className="text-xs font-medium text-indigo-400 hover:text-indigo-300"
            >
              View All Runs →
            </button>
          </div>
          {recentRuns.length === 0 ? (
            <div className="flex h-48 flex-col items-center justify-center rounded-xl border border-dashed border-slate-800 text-sm text-slate-400">
              No test runs yet. Click "Run Demo Smoke Suite" above to execute your first automated run.
            </div>
          ) : (
            <div className="space-y-3">
              {recentRuns.slice(0, 6).map((run) => (
                <RunTrendRow key={run.id} run={run} onClick={() => onOpenRun(run.id)} />
              ))}
            </div>
          )}
        </div>

        <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
          <h2 className="mb-4 text-base font-semibold text-white">Top Failing / Flaky Cases</h2>
          {!analytics || analytics.flaky_cases.length === 0 ? (
            <div className="flex h-48 flex-col items-center justify-center rounded-xl border border-dashed border-slate-800 px-4 text-center text-sm text-slate-400">
              <CheckCircle2 className="mb-2 h-8 w-8 text-emerald-500/60" />
              Zero failures detected across recent executions.
            </div>
          ) : (
            <div className="space-y-3">
              {analytics.flaky_cases.map((fc) => (
                <div
                  key={fc.test_case_name}
                  className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/60 p-3"
                >
                  <div className="min-w-0 pr-3">
                    <div className="truncate text-sm font-medium text-slate-200">
                      {fc.test_case_name}
                    </div>
                    <div className="text-xs text-slate-400">
                      {fc.failures} failed / {fc.total_executions} runs
                    </div>
                  </div>
                  <span className="inline-flex items-center gap-1 rounded-full bg-rose-500/15 px-2.5 py-1 text-xs font-semibold text-rose-400">
                    <XCircle className="h-3.5 w-3.5" />
                    {Math.round((fc.failures / fc.total_executions) * 100)}%
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}

function StatCard({
  label,
  value,
  sub,
  icon,
}: {
  label: string;
  value: string;
  sub: string;
  icon: React.ReactNode;
}) {
  return (
    <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
      <div className="flex items-center justify-between">
        <span className="text-xs font-medium uppercase tracking-wider text-slate-400">{label}</span>
        {icon}
      </div>
      <div className="mt-2 text-2xl font-bold text-white">{value}</div>
      <div className="mt-1 text-xs text-slate-400">{sub}</div>
    </div>
  );
}

function RunTrendRow({ run, onClick }: { run: TestRun; onClick: () => void }) {
  const pct = run.total_cases > 0 ? Math.round((run.passed_cases / run.total_cases) * 100) : 0;
  const badgeColor =
    run.status === 'passed'
      ? 'bg-emerald-500/15 text-emerald-400 border-emerald-500/30'
      : run.status === 'running'
        ? 'bg-cyan-500/15 text-cyan-400 border-cyan-500/30'
        : 'bg-rose-500/15 text-rose-400 border-rose-500/30';

  return (
    <button
      onClick={onClick}
      className="w-full rounded-xl border border-slate-800 bg-slate-950/60 p-3 text-left transition hover:border-slate-700 hover:bg-slate-900"
    >
      <div className="flex items-center justify-between gap-3">
        <div className="flex items-center gap-2.5">
          <span className={`rounded-full border px-2.5 py-0.5 text-xs font-semibold uppercase ${badgeColor}`}>
            {run.status}
          </span>
          <span className="font-mono text-xs text-slate-300">{run.id.slice(0, 8)}</span>
          <span className="text-xs text-slate-400">
            {run.device_udids.join(', ')} • {run.trigger}
          </span>
        </div>
        <div className="text-xs text-slate-400">
          {run.passed_cases}/{run.total_cases} passed • {run.duration_ms}ms
        </div>
      </div>
      <div className="mt-2 h-1.5 w-full overflow-hidden rounded-full bg-slate-800">
        <div
          className={`h-full transition-all ${run.failed_cases > 0 ? 'bg-amber-500' : 'bg-emerald-500'}`}
          style={{ width: `${pct}%` }}
        />
      </div>
    </button>
  );
}
