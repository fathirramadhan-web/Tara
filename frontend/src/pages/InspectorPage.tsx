import { useEffect, useMemo, useState } from 'react';
import {
  ArrowDown,
  ArrowLeft,
  ArrowUp,
  BookmarkPlus,
  Crosshair,
  MousePointerClick,
  Play,
  PlusCircle,
  Radio,
  RefreshCw,
  RotateCcw,
  Search,
  Square,
} from 'lucide-react';
import { api } from '../api';
import type {
  DeviceInfo,
  ExecutionProfile,
  InspectorSnapshotPayload,
  LocatorStrategy,
  Project,
  TestCase,
  UiNode,
} from '../types';

interface Props {
  projects: Project[];
  executionProfiles: ExecutionProfile[];
  devices: DeviceInfo[];
}

export function InspectorPage({ projects, executionProfiles, devices }: Props) {
  const [profileId, setProfileId] = useState('profile-virtual-sim');
  const [deviceUdid, setDeviceUdid] = useState('virtual-pixel-8');
  const [projectId, setProjectId] = useState(projects[0]?.id ?? '');
  const [attachOnly, setAttachOnly] = useState(true);
  const [sessionId, setSessionId] = useState<string | null>(null);
  const [snapshot, setSnapshot] = useState<InspectorSnapshotPayload | null>(null);
  const [selectedNode, setSelectedNode] = useState<UiNode | null>(null);
  const [hoveredNodeId, setHoveredNodeId] = useState<string | null>(null);
  const [searchTerm, setSearchTerm] = useState('');
  const [tapMode, setTapMode] = useState<'inspect' | 'tap'>('inspect');
  const [recordMode, setRecordMode] = useState(false);
  const [recordCases, setRecordCases] = useState<TestCase[]>([]);
  const [recordCaseId, setRecordCaseId] = useState('');
  const [typeInput, setTypeInput] = useState('');
  const [testStrategy, setTestStrategy] = useState<LocatorStrategy>('accessibility_id');
  const [testSelector, setTestSelector] = useState('');
  const [locatorMatchCount, setLocatorMatchCount] = useState<number | null>(null);
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState('');

  useEffect(() => {
    if (!projectId && projects.length > 0) setProjectId(projects[0].id);
  }, [projects, projectId]);

  useEffect(() => {
    api.listTestCases().then((list) => {
      setRecordCases(list);
      if (list.length > 0 && !recordCaseId) setRecordCaseId(list[0].id);
    }).catch(() => {});
  }, []);

  const flatNodes = useMemo(() => {
    const out: UiNode[] = [];
    if (!snapshot) return out;
    const walk = (n: UiNode) => {
      out.push(n);
      n.children.forEach(walk);
    };
    walk(snapshot.parsed.root);
    return out;
  }, [snapshot]);

  async function refreshSnapshot(sid = sessionId) {
    if (!sid) return;
    setBusy(true);
    try {
      const snap = await api.inspectorSnapshot(sid);
      setSnapshot(snap);
      const initialNode = snap.parsed.root.children[0]?.children[0] ?? snap.parsed.root;
      setSelectedNode(initialNode);
      setLocatorMatchCount(null);
      if (initialNode.candidates[0]) {
        setTestStrategy(initialNode.candidates[0].strategy);
        setTestSelector(initialNode.candidates[0].selector);
      }
    } finally {
      setBusy(false);
    }
  }

  async function startSession() {
    setBusy(true);
    setNotice('');
    try {
      const res = await api.startInspectorSession({
        execution_profile_id: profileId,
        project_id: projectId || undefined,
        device_udid: deviceUdid,
        attach_only: attachOnly,
      });
      setSessionId(res.session_id);
      await refreshSnapshot(res.session_id);
    } catch (err) {
      setNotice(err instanceof Error ? err.message : 'Failed starting session');
    } finally {
      setBusy(false);
    }
  }

  async function closeSession() {
    const sid = sessionId;
    if (!sid) return;
    setBusy(true);
    try {
      await api.closeInspectorSession(sid);
    } catch {
    } finally {
      setSessionId(null);
      setSnapshot(null);
      setSelectedNode(null);
      setLocatorMatchCount(null);
      setBusy(false);
    }
  }

  async function appendRecordedStep(name: string, action: TestCase['steps'][number]['action']) {
    if (!recordMode || !recordCaseId) return;
    const tc = await api.getTestCase(recordCaseId);
    const next = {
      ...tc,
      steps: [
        ...tc.steps,
        {
          id: crypto.randomUUID(),
          name,
          action,
          disabled: false,
          continue_on_fail: false,
          screenshot_after: false,
        },
      ],
    };
    await api.updateTestCase(tc.id, next);
    setNotice(`Recorded step "${name}" into ${tc.name}`);
  }

  async function handleNodeClickOnScreen(node: UiNode) {
    setSelectedNode(node);
    const best = node.candidates[0];
    if (best) {
      setTestStrategy(best.strategy);
      setTestSelector(best.selector);
    }
    if (tapMode === 'tap' && sessionId && node.bounds) {
      const cx = Math.round((node.bounds.left + node.bounds.right) / 2);
      const cy = Math.round((node.bounds.top + node.bounds.bottom) / 2);
      await api.inspectorAction(sessionId, { kind: 'tap_coordinates', x: cx, y: cy });
      if (best) {
        await appendRecordedStep(`Tap ${node.text || best.selector}`, {
          type: 'tap',
          strategy: best.strategy,
          selector: best.selector,
        });
      }
      await refreshSnapshot();
    }
  }

  async function runTapSelected() {
    if (!sessionId || !selectedNode) return;
    const best = selectedNode.candidates[0];
    if (!best) return;
    await api.inspectorAction(sessionId, {
      kind: 'tap_element',
      strategy: best.strategy,
      selector: best.selector,
    });
    await appendRecordedStep(`Tap ${selectedNode.text || best.selector}`, {
      type: 'tap',
      strategy: best.strategy,
      selector: best.selector,
    });
    await refreshSnapshot();
  }

  async function runTypeSelected() {
    if (!sessionId || !selectedNode) return;
    const best = selectedNode.candidates[0];
    if (!best) return;
    await api.inspectorAction(sessionId, {
      kind: 'type_element',
      strategy: best.strategy,
      selector: best.selector,
      text: typeInput,
    });
    await appendRecordedStep(`Type into ${best.selector}`, {
      type: 'type_text',
      strategy: best.strategy,
      selector: best.selector,
      text: typeInput,
      clear_first: true,
    });
    setTypeInput('');
    await refreshSnapshot();
  }

  async function runTestLocator() {
    if (!sessionId) return;
    if (!testSelector.trim()) {
      setNotice('Enter a locator selector or click "Load in Tester"');
      return;
    }
    const res = await api.inspectorTestLocator(sessionId, testStrategy, testSelector.trim());
    setLocatorMatchCount(res.count);
  }

  async function saveToRepo() {
    if (!projectId || !selectedNode || selectedNode.candidates.length === 0) return;
    const best = selectedNode.candidates[0];
    const cleanName = (selectedNode.resource_id.split(':id/')[1] || selectedNode.text || 'element')
      .toLowerCase()
      .replace(/[^a-z0-9]+/g, '_');
    await api.createLocator({
      project_id: projectId,
      name: `inspected.${cleanName}`,
      screen: snapshot?.current_context ?? 'Screen',
      strategy: best.strategy,
      selector: best.selector,
      fallback_selectors: selectedNode.candidates.slice(1, 3),
      notes: 'Captured from TARA Live Element Inspector',
    });
    setNotice(`Saved locator inspected.${cleanName} to repository`);
  }

  const w = snapshot?.parsed.screen_width ?? 1080;
  const h = snapshot?.parsed.screen_height ?? 1920;

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-4">
        <div className="flex flex-wrap items-center gap-2">
          <select
            value={profileId}
            onChange={(e) => setProfileId(e.target.value)}
            disabled={!!sessionId}
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
          >
            {executionProfiles.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
          <select
            value={deviceUdid}
            onChange={(e) => {
              const nextUdid = e.target.value;
              setDeviceUdid(nextUdid);
              if (!nextUdid.startsWith('virtual-') && profileId === 'profile-virtual-sim') {
                setProfileId('profile-local-appium');
                setAttachOnly(true);
              }
            }}
            disabled={!!sessionId}
            className="rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-white"
          >
            {devices.map((d) => (
              <option key={d.udid} value={d.udid}>
                {d.model} ({d.udid})
              </option>
            ))}
          </select>
          <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-300">
            <input
              type="checkbox"
              checked={attachOnly}
              disabled={!!sessionId}
              onChange={(e) => setAttachOnly(e.target.checked)}
            />
            Attach Current Screen
          </label>
          {!sessionId ? (
            <button
              onClick={startSession}
              disabled={busy}
              className="inline-flex items-center gap-1.5 rounded-xl bg-indigo-600 px-4 py-2 text-xs font-semibold text-white hover:bg-indigo-500"
            >
              <Play className="h-3.5 w-3.5" />
              {busy ? 'Connecting...' : 'Start Inspector Session'}
            </button>
          ) : (
            <button
              onClick={closeSession}
              className="inline-flex items-center gap-1.5 rounded-xl bg-rose-600 px-4 py-2 text-xs font-semibold text-white hover:bg-rose-500"
            >
              <Square className="h-3.5 w-3.5" />
              End Session
            </button>
          )}
        </div>

        <div className="flex flex-wrap items-center gap-2">
          <label className="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-200">
            <Radio className={`h-3.5 w-3.5 ${recordMode ? 'text-rose-500 animate-pulse' : 'text-slate-500'}`} />
            <input
              type="checkbox"
              checked={recordMode}
              onChange={(e) => setRecordMode(e.target.checked)}
              className="hidden"
            />
            {recordMode ? 'Recording ON' : 'Record Actions'}
          </label>
          {recordMode && (
            <select
              value={recordCaseId}
              onChange={(e) => setRecordCaseId(e.target.value)}
              className="rounded-xl border border-rose-500/40 bg-slate-950 px-3 py-2 text-xs text-rose-200"
            >
              {recordCases.map((tc) => (
                <option key={tc.id} value={tc.id}>
                  Into: {tc.name}
                </option>
              ))}
            </select>
          )}
          {notice && <span className="text-xs font-medium text-emerald-400">{notice}</span>}
        </div>
      </div>

      {!snapshot ? (
        <div className="flex h-[520px] flex-col items-center justify-center rounded-2xl border border-dashed border-slate-800 bg-slate-900/40 text-center">
          <Crosshair className="mb-3 h-10 w-10 text-indigo-400" />
          <h3 className="text-base font-semibold text-white">Live Element Inspector & Screen Mirror</h3>
          <p className="mt-1 max-w-md text-xs text-slate-400">
            Start a session using the Virtual Android Simulator or a connected Appium 2 device to
            mirror the live screen, inspect XML/WebView trees, test locators, and record steps.
          </p>
        </div>
      ) : (
        <div className="grid grid-cols-1 gap-4 lg:grid-cols-12">
          <div className="space-y-3 rounded-2xl border border-slate-800 bg-slate-900/70 p-4 lg:col-span-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <div className="flex items-center gap-1">
                <button
                  onClick={() => setTapMode('inspect')}
                  className={`rounded-lg px-2.5 py-1 text-xs font-medium ${
                    tapMode === 'inspect' ? 'bg-indigo-600 text-white' : 'bg-slate-800 text-slate-300'
                  }`}
                >
                  Inspect
                </button>
                <button
                  onClick={() => setTapMode('tap')}
                  className={`rounded-lg px-2.5 py-1 text-xs font-medium ${
                    tapMode === 'tap' ? 'bg-cyan-600 text-white' : 'bg-slate-800 text-slate-300'
                  }`}
                >
                  Interact
                </button>
              </div>
              <div className="flex items-center gap-1">
                <button
                  onClick={() => refreshSnapshot()}
                  className="rounded-lg bg-slate-800 p-1.5 text-slate-200 hover:bg-slate-700"
                  title="Refresh"
                >
                  <RefreshCw className={`h-3.5 w-3.5 ${busy ? 'animate-spin' : ''}`} />
                </button>
                <button
                  onClick={async () => {
                    if (!sessionId) return;
                    await api.inspectorAction(sessionId, { kind: 'swipe', direction: 'up' });
                    await refreshSnapshot();
                  }}
                  className="rounded-lg bg-slate-800 p-1.5 text-slate-200 hover:bg-slate-700"
                  title="Swipe Up"
                >
                  <ArrowUp className="h-3.5 w-3.5" />
                </button>
                <button
                  onClick={async () => {
                    if (!sessionId) return;
                    await api.inspectorAction(sessionId, { kind: 'swipe', direction: 'down' });
                    await refreshSnapshot();
                  }}
                  className="rounded-lg bg-slate-800 p-1.5 text-slate-200 hover:bg-slate-700"
                  title="Swipe Down"
                >
                  <ArrowDown className="h-3.5 w-3.5" />
                </button>
                <button
                  onClick={async () => {
                    if (!sessionId) return;
                    await api.inspectorAction(sessionId, { kind: 'press_back' });
                    await refreshSnapshot();
                  }}
                  className="rounded-lg bg-slate-800 p-1.5 text-slate-200 hover:bg-slate-700"
                  title="Back"
                >
                  <ArrowLeft className="h-3.5 w-3.5" />
                </button>
                <button
                  onClick={async () => {
                    if (!sessionId) return;
                    await api.inspectorAction(sessionId, { kind: 'reset_app' });
                    await refreshSnapshot();
                  }}
                  className="rounded-lg bg-slate-800 p-1.5 text-slate-200 hover:bg-slate-700"
                  title="Relaunch App"
                >
                  <RotateCcw className="h-3.5 w-3.5" />
                </button>
              </div>
            </div>

            <div className="flex items-center gap-2">
              <span className="text-[11px] text-slate-400">Context:</span>
              <select
                value={snapshot.current_context}
                onChange={async (e) => {
                  if (!sessionId) return;
                  await api.inspectorAction(sessionId, {
                    kind: 'switch_context',
                    context_name: e.target.value,
                  });
                  await refreshSnapshot();
                }}
                className="flex-1 rounded-lg border border-slate-700 bg-slate-950 px-2 py-1 font-mono text-xs text-cyan-300"
              >
                {snapshot.contexts.map((ctx) => (
                  <option key={ctx} value={ctx}>
                    {ctx}
                  </option>
                ))}
              </select>
            </div>

            <div className="relative mx-auto w-full max-w-[300px] overflow-hidden rounded-2xl border-2 border-slate-700 bg-black shadow-2xl">
              <img
                src={`data:image/png;base64,${snapshot.screenshot_base64}`}
                alt="Device Screen"
                className="block h-auto w-full select-none"
              />
              <svg
                viewBox={`0 0 ${w} ${h}`}
                className="absolute inset-0 h-full w-full"
              >
                {flatNodes
                  .filter((n) => n.bounds && n.bounds.right > n.bounds.left && n.bounds.bottom > n.bounds.top)
                  .map((n) => {
                    const b = n.bounds!;
                    const isSel = selectedNode?.node_id === n.node_id;
                    const isHov = hoveredNodeId === n.node_id;
                    return (
                      <rect
                        key={n.node_id}
                        x={b.left}
                        y={b.top}
                        width={b.right - b.left}
                        height={b.bottom - b.top}
                        fill={
                          isSel
                            ? 'rgba(34, 211, 238, 0.22)'
                            : isHov
                              ? 'rgba(99, 102, 241, 0.22)'
                              : 'transparent'
                        }
                        stroke={isSel ? '#22d3ee' : isHov ? '#818cf8' : 'rgba(148,163,184,0.22)'}
                        strokeWidth={isSel ? 6 : 3}
                        className="cursor-pointer"
                        onMouseEnter={() => setHoveredNodeId(n.node_id)}
                        onMouseLeave={() => setHoveredNodeId(null)}
                        onClick={() => void handleNodeClickOnScreen(n)}
                      />
                    );
                  })}
              </svg>
            </div>
          </div>

          <div className="flex flex-col rounded-2xl border border-slate-800 bg-slate-900/70 p-4 lg:col-span-4">
            <div className="mb-3 flex items-center gap-2 rounded-xl border border-slate-800 bg-slate-950 px-3 py-1.5">
              <Search className="h-3.5 w-3.5 text-slate-400" />
              <input
                value={searchTerm}
                onChange={(e) => setSearchTerm(e.target.value)}
                placeholder="Search XML tree by text, id, class..."
                className="w-full bg-transparent text-xs text-white focus:outline-none"
              />
            </div>
            <div className="max-h-[540px] flex-1 overflow-auto font-mono text-xs">
              <TreeBranch
                node={snapshot.parsed.root}
                depth={0}
                selectedId={selectedNode?.node_id ?? null}
                search={searchTerm.toLowerCase()}
                onSelect={(n) => {
                  setSelectedNode(n);
                  if (n.candidates[0]) {
                    setTestStrategy(n.candidates[0].strategy);
                    setTestSelector(n.candidates[0].selector);
                  }
                }}
              />
            </div>
          </div>

          <div className="space-y-4 rounded-2xl border border-slate-800 bg-slate-900/70 p-4 lg:col-span-4">
            {selectedNode ? (
              <>
                <div className="flex items-center justify-between">
                  <h3 className="text-sm font-semibold text-white">Selected Element</h3>
                  <button
                    onClick={saveToRepo}
                    className="inline-flex items-center gap-1 rounded-lg bg-slate-800 px-2.5 py-1 text-xs text-cyan-300 hover:bg-slate-700"
                  >
                    <BookmarkPlus className="h-3.5 w-3.5" />
                    Save to Repo
                  </button>
                </div>

                <div className="space-y-1 rounded-xl border border-slate-800 bg-slate-950 p-3 font-mono text-[11px] text-slate-300">
                  <div><span className="text-slate-500">class:</span> {selectedNode.class_name}</div>
                  {selectedNode.resource_id && (
                    <div><span className="text-slate-500">resource-id:</span> {selectedNode.resource_id}</div>
                  )}
                  {selectedNode.content_desc && (
                    <div><span className="text-slate-500">content-desc:</span> {selectedNode.content_desc}</div>
                  )}
                  {selectedNode.text && (
                    <div><span className="text-slate-500">text:</span> {selectedNode.text}</div>
                  )}
                  {selectedNode.bounds && (
                    <div>
                      <span className="text-slate-500">bounds:</span> [{selectedNode.bounds.left},
                      {selectedNode.bounds.top}][{selectedNode.bounds.right},
                      {selectedNode.bounds.bottom}]
                    </div>
                  )}
                </div>

                <div className="space-y-2">
                  <div className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                    Recommended Locators
                  </div>
                  {selectedNode.candidates.slice(0, 4).map((c, i) => (
                    <div
                      key={i}
                      className="rounded-xl border border-slate-800 bg-slate-950/70 p-2.5"
                    >
                      <div className="flex items-center justify-between text-xs">
                        <span className="font-semibold text-indigo-300">{c.strategy}</span>
                        <span className="rounded bg-emerald-500/15 px-1.5 py-0.5 text-[10px] font-bold text-emerald-400">
                          Score {c.score}
                        </span>
                      </div>
                      <div className="mt-1 break-all font-mono text-[11px] text-slate-200">
                        {c.selector}
                      </div>
                      <div className="mt-1.5 flex gap-2">
                        <button
                          onClick={() => {
                            setTestStrategy(c.strategy);
                            setTestSelector(c.selector);
                          }}
                          className="text-[11px] text-cyan-400 hover:underline"
                        >
                          Load in Tester
                        </button>
                        {recordCaseId && (
                          <button
                            onClick={() =>
                              appendRecordedStep(`Tap ${selectedNode.text || c.selector}`, {
                                type: 'tap',
                                strategy: c.strategy,
                                selector: c.selector,
                              })
                            }
                            className="inline-flex items-center gap-1 text-[11px] text-indigo-400 hover:underline"
                          >
                            <PlusCircle className="h-3 w-3" /> Add Tap Step
                          </button>
                        )}
                      </div>
                    </div>
                  ))}
                </div>

                <div className="space-y-2 rounded-xl border border-slate-800 bg-slate-950/70 p-3">
                  <div className="text-xs font-semibold text-white">Live Actions</div>
                  <div className="flex gap-2">
                    <button
                      onClick={runTapSelected}
                      className="inline-flex items-center gap-1 rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-indigo-500"
                    >
                      <MousePointerClick className="h-3.5 w-3.5" />
                      Tap Element
                    </button>
                  </div>
                  <div className="flex gap-2">
                    <input
                      value={typeInput}
                      onChange={(e) => setTypeInput(e.target.value)}
                      placeholder="Text to send..."
                      className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-xs text-white"
                    />
                    <button
                      onClick={runTypeSelected}
                      className="rounded-lg bg-cyan-600 px-3 py-1.5 text-xs font-semibold text-white hover:bg-cyan-500"
                    >
                      Send Keys
                    </button>
                  </div>
                </div>

                <div className="space-y-2 rounded-xl border border-slate-800 bg-slate-950/70 p-3">
                  <div className="flex items-center justify-between">
                    <span className="text-xs font-semibold text-white">Test Locator Live</span>
                    {locatorMatchCount !== null && (
                      <span className="text-xs font-semibold text-emerald-400">
                        {locatorMatchCount} match(es)
                      </span>
                    )}
                  </div>
                  <div className="flex gap-2">
                    <input
                      value={testSelector}
                      onChange={(e) => setTestSelector(e.target.value)}
                      className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 font-mono text-xs text-white"
                    />
                    <button
                      onClick={runTestLocator}
                      className="rounded-lg bg-slate-800 px-3 py-1.5 text-xs font-semibold text-white hover:bg-slate-700"
                    >
                      Test
                    </button>
                  </div>
                </div>
              </>
            ) : (
              <div className="text-xs text-slate-400">Select an element from the screen or XML tree.</div>
            )}
          </div>
        </div>
      )}
    </div>
  );
}

function TreeBranch({
  node,
  depth,
  selectedId,
  search,
  onSelect,
}: {
  node: UiNode;
  depth: number;
  selectedId: string | null;
  search: string;
  onSelect: (n: UiNode) => void;
}) {
  const matchesSearch =
    !search ||
    node.class_name.toLowerCase().includes(search) ||
    node.text.toLowerCase().includes(search) ||
    node.resource_id.toLowerCase().includes(search) ||
    node.content_desc.toLowerCase().includes(search);

  return (
    <div>
      {matchesSearch && (
        <button
          onClick={() => onSelect(node)}
          style={{ paddingLeft: `${depth * 12 + 8}px` }}
          className={`flex w-full items-center gap-1.5 rounded py-1 pr-2 text-left transition ${
            selectedId === node.node_id
              ? 'bg-cyan-500/20 text-cyan-200'
              : 'text-slate-300 hover:bg-slate-800/80'
          }`}
        >
          <span className="text-indigo-400">&lt;{node.tag.split('.').pop()}&gt;</span>
          {node.resource_id && (
            <span className="truncate text-amber-300">#{node.resource_id.split(':id/').pop()}</span>
          )}
          {node.text && <span className="truncate text-emerald-300">"{node.text}"</span>}
        </button>
      )}
      {node.children.map((c) => (
        <TreeBranch
          key={c.node_id}
          node={c}
          depth={depth + 1}
          selectedId={selectedId}
          search={search}
          onSelect={onSelect}
        />
      ))}
    </div>
  );
}
