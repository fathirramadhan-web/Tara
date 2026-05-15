import { useEffect, useState } from 'react';
import {
  CheckCircle2,
  ExternalLink,
  FileCode2,
  FileSpreadsheet,
  Play,
  StopCircle,
  Terminal,
  XCircle,
} from 'lucide-react';
import { api } from '../api';
import type {
  DeviceInfo,
  ExecutionProfile,
  Project,
  TestRun,
  TestSuite,
} from '../types';

interface Props {
  projects: Project[];
  executionProfiles: ExecutionProfile[];
  devices: DeviceInfo[];
  selectedRunId: string | null;
  onSelectRunId: (id: string) => void;
  runs: TestRun[];
  onRefreshRuns: () => Promise<void>;
  runLogs: { run_id: string; device_udid: string; level: string; message: string; timestamp: string }[];
}

export function RunsPage({
  projects,
  executionProfiles,
  devices,
  selectedRunId,
  onSelectRunId,
  runs,
  onRefreshRuns,
  runLogs,
}: Props) {
  const [activeRun, setActiveRun] = useState<TestRun | null>(null);
  const [projectId, setProjectId] = useState(projects[0]?.id ?? '');
  const [suites, setSuites] = useState<TestSuite[]>([]);
  const [suiteId, setSuiteId] = useState('');
  const [profileId, setProfileId] = useState('profile-virtual-sim');
  const [selectedDevices, setSelectedDevices] = useState<string[]>(['virtual-pixel-8']);
  const [parallelWorkers, setParallelWorkers] = useState(2);
  const [lightboxImg, setLightboxImg] = useState<string | null>(null);

  useEffect(() => {
    if (!projectId && projects.length > 0) setProjectId(projects[0].id);
  }, [projects, projectId]);

  useEffect(() => {
    if (!projectId) return;
    api.listSuites(projectId).then((list) => {
      setSuites(list);
      setSuiteId(list[0]?.id ?? '');
    }).catch(() => {});
  }, [projectId]);

  useEffect(() => {
    if (!selectedRunId && runs.length > 0) {
      onSelectRunId(runs[0].id);
    }
  }, [runs, selectedRunId]);

  useEffect(() => {
    if (!selectedRunId) return;
    void loadRunDetail(selectedRunId);
    const runMeta = runs.find((r) => r.id === selectedRunId);
    if (runMeta?.status === 'running') {
      const timer = setInterval(() => void loadRunDetail(selectedRunId), 1200);
      return () => clearInterval(timer);
    }
  }, [selectedRunId, runs]);

  async function loadRunDetail(id: string) {
    try {
      const full = await api.getRun(id);
      setActiveRun(full);
    } catch {
    }
  }

  async function triggerRun() {
    if (!projectId) return;
    const devs = selectedDevices.length > 0 ? selectedDevices : ['virtual-pixel-8'];
    const created = await api.startRun({
      project_id: projectId,
      suite_id: suiteId || undefined,
      execution_profile_id: profileId,
      device_udids: devs,
      parallel_workers: parallelWorkers,
    });
    await onRefreshRuns();
    onSelectRunId(created.id);
  }

  function toggleDevice(udid: string) {
    setSelectedDevices((prev) =>
      prev.includes(udid) ? prev.filter((d) => d !== udid) : [...prev, udid]
    );
  }

  const filteredLogs = runLogs.filter((l) => !activeRun || l.run_id === activeRun.id);

  return (
    <div className="space-y-5">
      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-2">
            <select
              value={projectId}
              onChange={(e) => setProjectId(e.target.value)}
              className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
            >
              {projects.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
            <select
              value={suiteId}
              onChange={(e) => setSuiteId(e.target.value)}
              className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
            >
              <option value="">All Suites</option>
              {suites.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name}
                </option>
              ))}
            </select>
            <select
              value={profileId}
              onChange={(e) => setProfileId(e.target.value)}
              className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
            >
              {executionProfiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
            <div className="flex items-center gap-2 rounded-xl border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-slate-300">
              <span>Workers: {parallelWorkers}</span>
              <input
                type="range"
                min={1}
                max={6}
                value={parallelWorkers}
                onChange={(e) => setParallelWorkers(Number(e.target.value))}
              />
            </div>
          </div>

          <button
            onClick={triggerRun}
            className="inline-flex items-center gap-2 rounded-xl bg-indigo-600 px-5 py-2.5 text-xs font-semibold text-white hover:bg-indigo-500"
          >
            <Play className="h-4 w-4" />
            Execute Parallel Run
          </button>
        </div>

        <div className="mt-3 flex flex-wrap items-center gap-2">
          <span className="text-xs text-slate-400">Target Devices:</span>
          {devices.map((d) => (
            <label
              key={d.udid}
              className={`inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1 text-xs transition ${
                selectedDevices.includes(d.udid)
                  ? 'border-cyan-500/60 bg-cyan-500/15 text-cyan-200'
                  : 'border-slate-800 bg-slate-950 text-slate-400'
              }`}
            >
              <input
                type="checkbox"
                checked={selectedDevices.includes(d.udid)}
                onChange={() => toggleDevice(d.udid)}
                className="hidden"
              />
              {d.model}
            </label>
          ))}
        </div>
      </div>

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-12">
        <div className="space-y-2 rounded-2xl border border-slate-800 bg-slate-900/70 p-4 lg:col-span-4">
          <h3 className="text-xs font-semibold uppercase tracking-wider text-slate-400">
            Execution History
          </h3>
          <div className="max-h-[620px] space-y-2 overflow-auto">
            {runs.map((r) => (
              <button
                key={r.id}
                onClick={() => onSelectRunId(r.id)}
                className={`w-full rounded-xl border p-3 text-left transition ${
                  selectedRunId === r.id
                    ? 'border-indigo-500/60 bg-indigo-950/30'
                    : 'border-slate-800 bg-slate-950/60 hover:border-slate-700'
                }`}
              >
                <div className="flex items-center justify-between">
                  <span className="font-mono text-xs font-semibold text-white">
                    #{r.id.slice(0, 8)}
                  </span>
                  <StatusBadge status={r.status} />
                </div>
                <div className="mt-1 text-xs text-slate-400">
                  {r.passed_cases}/{r.total_cases} passed • {r.duration_ms}ms • {r.parallel_workers}w
                </div>
                <div className="mt-0.5 truncate font-mono text-[11px] text-slate-500">
                  {r.device_udids.join(', ')}
                </div>
              </button>
            ))}
          </div>
        </div>

        <div className="space-y-4 lg:col-span-8">
          {!activeRun ? (
            <div className="flex h-64 items-center justify-center rounded-2xl border border-dashed border-slate-800 text-sm text-slate-400">
              Select a run or trigger a new parallel execution above.
            </div>
          ) : (
            <>
              <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
                <div>
                  <div className="flex items-center gap-2.5">
                    <StatusBadge status={activeRun.status} />
                    <span className="font-mono text-sm font-bold text-white">
                      Run {activeRun.id.slice(0, 8)}
                    </span>
                  </div>
                  <div className="mt-1 text-xs text-slate-400">
                    Passed: {activeRun.passed_cases} • Failed: {activeRun.failed_cases} • Total:{' '}
                    {activeRun.total_cases} • Duration: {activeRun.duration_ms}ms
                  </div>
                </div>

                <div className="flex flex-wrap items-center gap-2">
                  {activeRun.status === 'running' && (
                    <button
                      onClick={() => api.abortRun(activeRun.id)}
                      className="inline-flex items-center gap-1 rounded-lg bg-rose-600 px-3 py-1.5 text-xs font-semibold text-white"
                    >
                      <StopCircle className="h-3.5 w-3.5" />
                      Abort
                    </button>
                  )}
                  <a
                    href={`/api/runs/${activeRun.id}/export/html`}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs text-white hover:bg-slate-700"
                  >
                    <ExternalLink className="h-3.5 w-3.5" />
                    HTML Report
                  </a>
                  <a
                    href={`/api/runs/${activeRun.id}/export/junit`}
                    download={`junit-${activeRun.id.slice(0, 8)}.xml`}
                    className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs text-white hover:bg-slate-700"
                  >
                    <FileCode2 className="h-3.5 w-3.5" />
                    JUnit XML
                  </a>
                  <a
                    href={`/api/runs/${activeRun.id}/export/allure`}
                    download={`allure-${activeRun.id.slice(0, 8)}.json`}
                    className="inline-flex items-center gap-1 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs text-white hover:bg-slate-700"
                  >
                    <FileSpreadsheet className="h-3.5 w-3.5" />
                    Allure JSON
                  </a>
                </div>
              </div>

              <div className="space-y-3">
                {activeRun.items.map((item) => (
                  <div
                    key={item.id}
                    className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4 space-y-3"
                  >
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div className="flex items-center gap-2">
                        {item.status === 'passed' ? (
                          <CheckCircle2 className="h-4 w-4 text-emerald-400" />
                        ) : (
                          <XCircle className="h-4 w-4 text-rose-400" />
                        )}
                        <span className="font-semibold text-white">{item.test_case_name}</span>
                      </div>
                      <span className="font-mono text-xs text-slate-400">
                        {item.device_udid} • Attempt {item.attempt} • {item.duration_ms}ms
                      </span>
                    </div>

                    {item.error_message && (
                      <div className="rounded-lg border border-rose-500/30 bg-rose-950/30 p-2.5 font-mono text-xs text-rose-300">
                        {item.error_message}
                      </div>
                    )}

                    <div className="space-y-1.5">
                      {item.step_results.map((s, idx) => (
                        <div
                          key={`${s.step_id}-${idx}`}
                          className="flex items-start justify-between gap-3 rounded-xl border border-slate-800 bg-slate-950/70 p-2.5 text-xs"
                        >
                          <div className="min-w-0 flex-1">
                            <div className="flex items-center gap-2">
                              <span
                                className={`h-2 w-2 rounded-full ${
                                  s.status === 'passed' ? 'bg-emerald-400' : 'bg-rose-400'
                                }`}
                              />
                              <span className="font-medium text-slate-200">{s.step_name}</span>
                              <span className="font-mono text-[10px] text-slate-500">
                                {s.action_type}
                              </span>
                            </div>
                            <div className="mt-0.5 pl-4 text-slate-400">{s.message}</div>
                          </div>
                          <div className="flex items-center gap-2">
                            <span className="font-mono text-[11px] text-slate-500">
                              {s.duration_ms}ms
                            </span>
                            {s.screenshot_path && (
                              <button
                                onClick={() => setLightboxImg(s.screenshot_path!)}
                                className="overflow-hidden rounded border border-slate-700 hover:border-cyan-400"
                              >
                                <img
                                  src={s.screenshot_path}
                                  alt="step screenshot"
                                  className="h-10 w-6 object-cover"
                                />
                              </button>
                            )}
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                ))}
              </div>

              <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-4 space-y-2">
                <div className="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-slate-400">
                  <Terminal className="h-4 w-4 text-cyan-400" />
                  Live WebSocket Execution Console
                </div>
                <div className="h-40 overflow-auto rounded-xl border border-slate-800 bg-black/70 p-3 font-mono text-[11px] text-slate-300">
                  {filteredLogs.length === 0 ? (
                    <span className="text-slate-500">Waiting for live execution logs...</span>
                  ) : (
                    filteredLogs.map((l, idx) => (
                      <div key={idx} className={l.level === 'ERROR' ? 'text-rose-400' : 'text-emerald-300'}>
                        [{l.device_udid}] {l.message}
                      </div>
                    ))
                  )}
                </div>
              </div>
            </>
          )}
        </div>
      </div>

      {lightboxImg && (
        <div
          onClick={() => setLightboxImg(null)}
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 p-6"
        >
          <img
            src={lightboxImg}
            alt="Screenshot Preview"
            className="max-h-[85vh] rounded-2xl border border-slate-700 shadow-2xl"
          />
        </div>
      )}
    </div>
  );
}

function StatusBadge({ status }: { status: string }) {
  const cls =
    status === 'passed'
      ? 'bg-emerald-500/20 text-emerald-300 border-emerald-500/30'
      : status === 'running'
        ? 'bg-cyan-500/20 text-cyan-300 border-cyan-500/30 animate-pulse'
        : 'bg-rose-500/20 text-rose-300 border-rose-500/30';
  return (
    <span className={`rounded-full border px-2.5 py-0.5 text-[10px] font-bold uppercase ${cls}`}>
      {status}
    </span>
  );
}
