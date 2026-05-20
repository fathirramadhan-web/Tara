import { useEffect, useState } from 'react';
import {
  Activity,
  Cpu,
  HardDriveUpload,
  Play,
  RefreshCw,
  Server,
  Smartphone,
  Square,
  Terminal,
  Trash2,
} from 'lucide-react';
import { api } from '../api';
import type { ApkArtifact, AppiumServerStatus, DeviceInfo } from '../types';

interface Props {
  devices: DeviceInfo[];
  onRefreshDevices: () => Promise<void>;
  appiumLogs: Record<string, string[]>;
  logcatLines: string[];
}

export function DevicesPage({ devices, onRefreshDevices, appiumLogs, logcatLines }: Props) {
  const [apks, setApks] = useState<ApkArtifact[]>([]);
  const [servers, setServers] = useState<AppiumServerStatus[]>([]);
  const [selectedUdid, setSelectedUdid] = useState<string>('virtual-pixel-8');
  const [selectedApkId, setSelectedApkId] = useState<string>('');
  const [pkgName, setPkgName] = useState('com.tara.shopdemo');
  const [verName, setVerName] = useState('1.0.0');
  const [apkFile, setApkFile] = useState<File | null>(null);
  const [logcatTail, setLogcatTail] = useState<string[]>([]);
  const [tagFilter, setTagFilter] = useState('');
  const [notice, setNotice] = useState('');

  const [newHost, setNewHost] = useState('127.0.0.1');
  const [newPort, setNewPort] = useState(4725);
  const [newName, setNewName] = useState('Appium Worker #2');
  const [adbTarget, setAdbTarget] = useState('127.0.0.1:16384');

  useEffect(() => {
    void loadAll();
  }, []);

  useEffect(() => {
    if (!selectedUdid && devices.length > 0) setSelectedUdid(devices[0].udid);
  }, [devices, selectedUdid]);

  async function loadAll() {
    const [a, s] = await Promise.all([api.listApks(), api.listAppiumServers()]);
    setApks(a);
    setServers(s);
    if (a.length > 0 && !selectedApkId) setSelectedApkId(a[0].id);
  }

  async function handleUploadApk() {
    if (!apkFile) return;
    const created = await api.uploadApk(apkFile, pkgName, verName);
    setApkFile(null);
    await loadAll();
    setSelectedApkId(created.id);
    setNotice(`Uploaded ${created.filename}`);
  }

  async function handleInstallApk(udid: string) {
    if (!selectedApkId) return;
    try {
      const res = await api.installApk(udid, selectedApkId);
      setNotice(res.output || `Installed APK to ${udid}`);
    } catch (err) {
      setNotice(err instanceof Error ? err.message : 'Install failed');
    }
  }

  async function handleReadLogcat(udid: string) {
    const lines = await api.getLogcat(udid);
    setLogcatTail(lines);
  }

  async function handleStartServer(id: string) {
    try {
      await api.startAppiumServer(id);
      await loadAll();
    } catch (err) {
      setNotice(err instanceof Error ? err.message : 'Failed to start Appium');
    }
  }

  async function handleStopServer(id: string) {
    await api.stopAppiumServer(id);
    await loadAll();
  }

  async function handleAddServer() {
    await api.upsertAppiumServer({
      id: `appium-${newPort}`,
      name: newName,
      host: newHost,
      port: newPort,
      base_path: '/',
      relaxed_security: true,
      allow_cors: true,
    });
    await loadAll();
  }

  return (
    <div className="space-y-6">
      {notice && (
        <div className="rounded-xl border border-cyan-500/30 bg-cyan-500/10 px-4 py-2.5 text-xs text-cyan-200">
          {notice}
        </div>
      )}

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Smartphone className="h-5 w-5 text-cyan-400" />
              <h2 className="text-base font-semibold text-white">
                Android Devices & Virtual Simulators ({devices.length})
              </h2>
            </div>
            <button
              onClick={onRefreshDevices}
              className="inline-flex items-center gap-1.5 rounded-lg bg-slate-800 px-3 py-1.5 text-xs text-slate-200 hover:bg-slate-700"
            >
              <RefreshCw className="h-3.5 w-3.5" />
              Scan ADB
            </button>
          </div>

          <div className="flex flex-wrap items-center gap-2 rounded-xl border border-slate-800 bg-slate-950/60 p-2.5">
            <input
              value={adbTarget}
              onChange={(e) => setAdbTarget(e.target.value)}
              placeholder="host:port e.g. 127.0.0.1:16384"
              className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-white"
            />
            <button
              onClick={async () => {
                try {
                  const res = await api.connectDevice(adbTarget);
                  setNotice(res.outputs.join(', ') || 'Connected');
                  await onRefreshDevices();
                } catch (err) {
                  setNotice(err instanceof Error ? err.message : 'Connect failed');
                }
              }}
              className="rounded-lg bg-cyan-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-cyan-500"
            >
              Connect ADB
            </button>
            <button
              onClick={async () => {
                try {
                  const res = await api.connectDevice('mumu');
                  setNotice(res.outputs.join(', ') || 'MuMu connected');
                  await onRefreshDevices();
                } catch (err) {
                  setNotice(err instanceof Error ? err.message : 'MuMu connect failed');
                }
              }}
              className="rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500"
            >
              Auto-Connect MuMu
            </button>
          </div>

          <div className="space-y-2.5">
            {devices.map((dev) => (
              <div
                key={dev.udid}
                className={`rounded-xl border p-3.5 transition ${
                  selectedUdid === dev.udid
                    ? 'border-cyan-500/50 bg-slate-950'
                    : 'border-slate-800 bg-slate-950/60'
                }`}
              >
                <div className="flex items-center justify-between">
                  <button
                    onClick={() => setSelectedUdid(dev.udid)}
                    className="text-left"
                  >
                    <div className="flex items-center gap-2">
                      <span className="font-semibold text-white">{dev.model}</span>
                      <span
                        className={`rounded-full px-2 py-0.5 text-[10px] font-bold uppercase ${
                          dev.is_virtual
                            ? 'bg-indigo-500/20 text-indigo-300'
                            : 'bg-emerald-500/20 text-emerald-300'
                        }`}
                      >
                        {dev.is_virtual ? 'Virtual' : dev.state}
                      </span>
                    </div>
                    <div className="mt-0.5 font-mono text-xs text-slate-400">
                      {dev.udid} • Android {dev.android_version} (API {dev.api_level}) • {dev.resolution}
                    </div>
                  </button>
                  <div className="flex items-center gap-2">
                    {selectedApkId && (
                      <button
                        onClick={() => handleInstallApk(dev.udid)}
                        className="rounded-lg bg-indigo-600 px-2.5 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500"
                      >
                        Install APK
                      </button>
                    )}
                    <button
                      onClick={() => handleReadLogcat(dev.udid)}
                      className="rounded-lg bg-slate-800 px-2.5 py-1.5 text-xs text-slate-200 hover:bg-slate-700"
                    >
                      Logcat
                    </button>
                  </div>
                </div>
              </div>
            ))}
          </div>
        </div>

        <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-5">
          <div className="flex items-center gap-2">
            <HardDriveUpload className="h-5 w-5 text-indigo-400" />
            <h2 className="text-base font-semibold text-white">APK Artifact Vault</h2>
          </div>
          <div className="grid grid-cols-1 gap-2 sm:grid-cols-3">
            <input
              type="file"
              accept=".apk"
              onChange={(e) => setApkFile(e.target.files?.[0] ?? null)}
              className="rounded-lg border border-slate-700 bg-slate-950 px-2 py-1.5 text-xs text-slate-300 sm:col-span-3"
            />
            <input
              value={pkgName}
              onChange={(e) => setPkgName(e.target.value)}
              placeholder="Package e.g. com.app"
              className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-white"
            />
            <input
              value={verName}
              onChange={(e) => setVerName(e.target.value)}
              placeholder="Version"
              className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-white"
            />
            <button
              onClick={handleUploadApk}
              disabled={!apkFile}
              className="rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500 disabled:opacity-50"
            >
              Upload APK
            </button>
          </div>

          <div className="space-y-2">
            {apks.length === 0 ? (
              <div className="rounded-xl border border-dashed border-slate-800 p-6 text-center text-xs text-slate-400">
                No APKs uploaded yet.
              </div>
            ) : (
              apks.map((apk) => (
                <div
                  key={apk.id}
                  className="flex items-center justify-between rounded-xl border border-slate-800 bg-slate-950/60 p-3 text-xs"
                >
                  <div>
                    <div className="font-semibold text-white">{apk.filename}</div>
                    <div className="font-mono text-slate-400">
                      {apk.package_name} v{apk.version_name} • {(apk.file_size_bytes / 1024).toFixed(1)} KB
                    </div>
                  </div>
                  <button
                    onClick={async () => {
                      await api.deleteApk(apk.id);
                      await loadAll();
                    }}
                    className="text-slate-500 hover:text-rose-400"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </div>
              ))
            )}
          </div>
        </div>
      </div>

      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex items-center gap-2">
            <Server className="h-5 w-5 text-emerald-400" />
            <h2 className="text-base font-semibold text-white">Appium 2 Server Lifecycle Manager</h2>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <input
              value={newName}
              onChange={(e) => setNewName(e.target.value)}
              className="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-xs text-white"
            />
            <input
              value={newHost}
              onChange={(e) => setNewHost(e.target.value)}
              className="w-28 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-xs text-white"
            />
            <input
              type="number"
              value={newPort}
              onChange={(e) => setNewPort(Number(e.target.value) || 4725)}
              className="w-20 rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-xs text-white"
            />
            <button
              onClick={handleAddServer}
              className="rounded-lg bg-slate-800 px-3 py-1.5 text-xs font-semibold text-white hover:bg-slate-700"
            >
              + Add Server
            </button>
          </div>
        </div>

        <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
          {servers.map((srv) => {
            const liveLines = appiumLogs[srv.config.id] ?? srv.recent_logs;
            return (
              <div
                key={srv.config.id}
                className="rounded-xl border border-slate-800 bg-slate-950/70 p-4 space-y-3"
              >
                <div className="flex items-center justify-between">
                  <div>
                    <div className="flex items-center gap-2">
                      <Cpu className="h-4 w-4 text-indigo-400" />
                      <span className="font-semibold text-white">{srv.config.name}</span>
                      <span
                        className={`rounded-full px-2 py-0.5 text-[10px] font-bold uppercase ${
                          srv.running
                            ? 'bg-emerald-500/20 text-emerald-300'
                            : 'bg-slate-800 text-slate-400'
                        }`}
                      >
                        {srv.running ? `Running (PID ${srv.pid ?? '?'})` : 'Stopped'}
                      </span>
                    </div>
                    <div className="mt-0.5 font-mono text-xs text-slate-400">{srv.url}</div>
                  </div>
                  <div className="flex items-center gap-2">
                    <button
                      onClick={async () => {
                        const p = await api.probeAppiumServer(srv.config.id);
                        setNotice(`Probe ${p.url}: ${p.reachable ? 'ONLINE' : 'UNREACHABLE'}`);
                      }}
                      className="rounded-lg bg-slate-800 px-2.5 py-1.5 text-xs text-slate-200 hover:bg-slate-700"
                    >
                      Probe
                    </button>
                    {!srv.running ? (
                      <button
                        onClick={() => handleStartServer(srv.config.id)}
                        className="inline-flex items-center gap-1 rounded-lg bg-emerald-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-emerald-500"
                      >
                        <Play className="h-3.5 w-3.5" />
                        Start
                      </button>
                    ) : (
                      <button
                        onClick={() => handleStopServer(srv.config.id)}
                        className="inline-flex items-center gap-1 rounded-lg bg-rose-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-rose-500"
                      >
                        <Square className="h-3.5 w-3.5" />
                        Stop
                      </button>
                    )}
                  </div>
                </div>

                <div className="h-36 overflow-auto rounded-lg border border-slate-800 bg-black/60 p-2.5 font-mono text-[11px] text-slate-300">
                  {liveLines.length === 0 ? (
                    <span className="text-slate-500">Appium server stdout/stderr logs will stream here...</span>
                  ) : (
                    liveLines.map((line, i) => <div key={i}>{line}</div>)
                  )}
                </div>
              </div>
            );
          })}
        </div>
      </div>

      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-3">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <Terminal className="h-5 w-5 text-amber-400" />
            <h2 className="text-base font-semibold text-white">ADB Logcat Console ({selectedUdid})</h2>
          </div>
          <div className="flex items-center gap-2">
            <input
              value={tagFilter}
              onChange={(e) => setTagFilter(e.target.value)}
              placeholder="Tag filter..."
              className="rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-xs text-white"
            />
            <button
              onClick={() => api.startLogcat(selectedUdid, tagFilter)}
              className="inline-flex items-center gap-1 rounded-lg bg-amber-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-amber-500"
            >
              <Activity className="h-3.5 w-3.5" />
              Stream Live
            </button>
            <button
              onClick={() => api.stopLogcat(selectedUdid)}
              className="rounded-lg bg-slate-800 px-3 py-1.5 text-xs text-slate-200 hover:bg-slate-700"
            >
              Stop
            </button>
          </div>
        </div>
        <div className="h-44 overflow-auto rounded-xl border border-slate-800 bg-black/70 p-3 font-mono text-[11px] text-amber-200/90">
          {[...logcatTail, ...logcatLines].slice(-150).map((line, i) => (
            <div key={i}>{line}</div>
          ))}
        </div>
      </div>
    </div>
  );
}
