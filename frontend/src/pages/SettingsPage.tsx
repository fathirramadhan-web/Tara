import { useEffect, useState } from 'react';
import { CheckCircle2, Cloud, Copy, GitBranch, RefreshCw, Save, Stethoscope, Trash2, XCircle } from 'lucide-react';
import { api } from '../api';
import type { DoctorReport, ExecutionProfile, ProviderKind, SettingsPayload, TestSuite } from '../types';

interface Props {
  doctor: DoctorReport | null;
  executionProfiles: ExecutionProfile[];
  onRefreshDoctor: () => Promise<void>;
  onRefreshProfiles: () => Promise<void>;
}

export function SettingsPage({
  doctor,
  executionProfiles,
  onRefreshDoctor,
  onRefreshProfiles,
}: Props) {
  const [settings, setSettings] = useState<SettingsPayload>({
    adb_path: '',
    android_home: '',
    appium_path: '',
  });
  const [suites, setSuites] = useState<TestSuite[]>([]);
  const [cicdProvider, setCicdProvider] = useState<'github' | 'gitlab'>('github');
  const [cicdSuiteId, setCicdSuiteId] = useState('');
  const [cicdProfileId, setCicdProfileId] = useState('profile-local-appium');
  const [cicdContent, setCicdContent] = useState('');
  const [notice, setNotice] = useState('');

  const [profName, setProfName] = useState('');
  const [profProvider, setProfProvider] = useState<ProviderKind>('local_appium');
  const [profUrl, setProfUrl] = useState('http://127.0.0.1:4723');
  const [profUser, setProfUser] = useState('');
  const [profKey, setProfKey] = useState('');
  const [profCaps, setProfCaps] = useState(
    '{\n  "platformName": "Android",\n  "appium:automationName": "UiAutomator2"\n}'
  );

  useEffect(() => {
    api.getSettings().then(setSettings).catch(() => {});
    api.listSuites().then((s) => {
      setSuites(s);
      if (s.length > 0) setCicdSuiteId(s[0].id);
    }).catch(() => {});
  }, []);

  useEffect(() => {
    api.cicdTemplate(cicdProvider, cicdSuiteId || '<SUITE_ID>', cicdProfileId)
      .then((r) => setCicdContent(r.content))
      .catch(() => {});
  }, [cicdProvider, cicdSuiteId, cicdProfileId]);

  async function savePaths() {
    await api.saveSettings(settings);
    await onRefreshDoctor();
    setNotice('Paths saved and Doctor refreshed');
  }

  async function createProfile() {
    if (!profName.trim()) return;
    let parsedCaps = {};
    try {
      parsedCaps = JSON.parse(profCaps);
    } catch {
      setNotice('Invalid Capabilities JSON');
      return;
    }
    await api.createExecutionProfile({
      name: profName.trim(),
      provider: profProvider,
      server_url: profUrl.trim(),
      username: profUser,
      access_key: profKey,
      capabilities: parsedCaps,
      record_video: true,
      screenshot_on_fail: true,
    });
    setProfName('');
    await onRefreshProfiles();
    setNotice('Saved execution profile');
  }

  return (
    <div className="space-y-6">
      {notice && (
        <div className="rounded-xl border border-emerald-500/30 bg-emerald-500/10 px-4 py-2 text-xs text-emerald-300">
          {notice}
        </div>
      )}

      <div className="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <Stethoscope className="h-5 w-5 text-cyan-400" />
              <h2 className="text-base font-semibold text-white">Environment Doctor</h2>
            </div>
            <button
              onClick={onRefreshDoctor}
              className="inline-flex items-center gap-1.5 rounded-lg bg-slate-800 px-3 py-1.5 text-xs text-white hover:bg-slate-700"
            >
              <RefreshCw className="h-3.5 w-3.5" />
              Re-check
            </button>
          </div>

          <div className="space-y-2">
            {doctor?.checks.map((chk) => (
              <div
                key={chk.name}
                className="flex items-start justify-between rounded-xl border border-slate-800 bg-slate-950/60 p-3 text-xs"
              >
                <div className="flex items-start gap-2.5">
                  {chk.ok ? (
                    <CheckCircle2 className="mt-0.5 h-4 w-4 text-emerald-400" />
                  ) : (
                    <XCircle className="mt-0.5 h-4 w-4 text-amber-400" />
                  )}
                  <div>
                    <div className="font-semibold text-white">{chk.name}</div>
                    <div className="font-mono text-[11px] text-slate-400">{chk.version_or_path}</div>
                    {!chk.ok && <div className="mt-1 text-amber-300">{chk.hint}</div>}
                  </div>
                </div>
              </div>
            ))}
          </div>
        </div>

        <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
          <h2 className="text-base font-semibold text-white">Toolchain Overrides</h2>
          <div className="space-y-3 text-xs">
            <div>
              <label className="text-slate-400">ANDROID_HOME</label>
              <input
                value={settings.android_home}
                onChange={(e) => setSettings({ ...settings, android_home: e.target.value })}
                placeholder="e.g. C:\Users\you\AppData\Local\Android\Sdk"
                className="mt-1 w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-white"
              />
            </div>
            <div>
              <label className="text-slate-400">ADB Executable Path</label>
              <input
                value={settings.adb_path}
                onChange={(e) => setSettings({ ...settings, adb_path: e.target.value })}
                placeholder="e.g. C:\Android\platform-tools\adb.exe"
                className="mt-1 w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-white"
              />
            </div>
            <div>
              <label className="text-slate-400">Appium CLI Path</label>
              <input
                value={settings.appium_path}
                onChange={(e) => setSettings({ ...settings, appium_path: e.target.value })}
                placeholder="e.g. C:\Users\you\AppData\Roaming\npm\appium.cmd"
                className="mt-1 w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-white"
              />
            </div>
            <button
              onClick={savePaths}
              className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-4 py-2 font-semibold text-white hover:bg-indigo-500"
            >
              <Save className="h-3.5 w-3.5" />
              Save Paths
            </button>
          </div>
        </div>
      </div>

      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
        <div className="flex items-center gap-2">
          <Cloud className="h-5 w-5 text-indigo-400" />
          <h2 className="text-base font-semibold text-white">
            Execution Profiles & Cloud Device Farms
          </h2>
        </div>

        <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
          {executionProfiles.map((ep) => (
            <div key={ep.id} className="rounded-xl border border-slate-800 bg-slate-950/60 p-3.5 text-xs">
              <div className="flex items-center justify-between">
                <span className="font-semibold text-white">{ep.name}</span>
                {!ep.id.startsWith('profile-virtual') && (
                  <button
                    onClick={async () => {
                      await api.deleteExecutionProfile(ep.id);
                      await onRefreshProfiles();
                    }}
                    className="text-slate-500 hover:text-rose-400"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                )}
              </div>
              <div className="mt-1 font-mono text-[11px] text-cyan-300">{ep.provider}</div>
              <div className="mt-1 truncate font-mono text-[11px] text-slate-400">{ep.server_url}</div>
            </div>
          ))}
        </div>

        <div className="grid grid-cols-1 gap-3 rounded-xl border border-slate-800 bg-slate-950/50 p-4 md:grid-cols-2">
          <input
            value={profName}
            onChange={(e) => setProfName(e.target.value)}
            placeholder="Profile name e.g. SauceLabs Android 14"
            className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
          />
          <select
            value={profProvider}
            onChange={(e) => setProfProvider(e.target.value as ProviderKind)}
            className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
          >
            <option value="local_appium">Local Appium 2</option>
            <option value="browser_stack">BrowserStack App Automate</option>
            <option value="sauce_labs">Sauce Labs</option>
            <option value="lambda_test">LambdaTest</option>
            <option value="remote_grid">Remote Grid</option>
            <option value="virtual_simulator">Virtual Simulator</option>
          </select>
          <input
            value={profUrl}
            onChange={(e) => setProfUrl(e.target.value)}
            placeholder="Hub URL"
            className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 font-mono text-xs text-white"
          />
          <div className="flex gap-2">
            <input
              value={profUser}
              onChange={(e) => setProfUser(e.target.value)}
              placeholder="Username (optional)"
              className="w-1/2 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
            />
            <input
              value={profKey}
              onChange={(e) => setProfKey(e.target.value)}
              placeholder="Access Key (optional)"
              className="w-1/2 rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
            />
          </div>
          <textarea
            value={profCaps}
            onChange={(e) => setProfCaps(e.target.value)}
            rows={4}
            className="rounded-lg border border-slate-700 bg-slate-950 p-2.5 font-mono text-xs text-emerald-300 md:col-span-2"
          />
          <button
            onClick={createProfile}
            className="w-fit rounded-xl bg-indigo-600 px-4 py-2 text-xs font-semibold text-white hover:bg-indigo-500"
          >
            + Add Execution Profile
          </button>
        </div>
      </div>

      <div className="rounded-2xl border border-slate-800 bg-slate-900/70 p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <GitBranch className="h-5 w-5 text-emerald-400" />
            <h2 className="text-base font-semibold text-white">CI/CD Pipeline Generator</h2>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            <select
              value={cicdProvider}
              onChange={(e) => setCicdProvider(e.target.value as 'github' | 'gitlab')}
              className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-white"
            >
              <option value="github">GitHub Actions</option>
              <option value="gitlab">GitLab CI</option>
            </select>
            <select
              value={cicdSuiteId}
              onChange={(e) => setCicdSuiteId(e.target.value)}
              className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-white"
            >
              {suites.map((s) => (
                <option key={s.id} value={s.id}>
                  {s.name}
                </option>
              ))}
            </select>
            <select
              value={cicdProfileId}
              onChange={(e) => setCicdProfileId(e.target.value)}
              className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-white"
            >
              {executionProfiles.map((p) => (
                <option key={p.id} value={p.id}>
                  {p.name}
                </option>
              ))}
            </select>
            <button
              onClick={() => navigator.clipboard.writeText(cicdContent)}
              className="inline-flex items-center gap-1 rounded-lg bg-slate-800 px-3 py-1.5 text-xs text-white hover:bg-slate-700"
            >
              <Copy className="h-3.5 w-3.5" />
              Copy YAML
            </button>
          </div>
        </div>
        <pre className="overflow-auto rounded-xl border border-slate-800 bg-slate-950 p-4 font-mono text-xs text-cyan-200">
          {cicdContent}
        </pre>
      </div>
    </div>
  );
}
