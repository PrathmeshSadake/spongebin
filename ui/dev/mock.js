// Sample data for working on the interface in a browser. Nothing here touches the disk.
import brand from '../../brand.json'
const G = 1e9, now = Date.now() / 1000
const wait = (ms) => new Promise((r) => setTimeout(r, ms))
const subs = {}
export const on = async (n, f) => { subs[n] = f }
let id = 0, cleared = 0
const made = new Map()
const item = (group, name, gb, o = {}) => { const i = build(group, name, gb, o); made.set(i.id, i); return i }
const build = (group, name, gb, o) => ({ id: `i${id++}`, rule: '', group, name, owner: name, what: 'Files the app makes again when it needs them.', rebuild: 'Rebuilt the next time it opens.', safety: 'safe', paths: [`/Users/sample/Library/Caches/${name}`], contentsOnly: false, minAgeDays: 0, size: gb * G, modified: now - 86400 * 20, selected: true, note: null, set: null, copies: [], ...o })
const review = { safety: 'review', selected: false }
const all = () => [
  item('browser', 'Google Chrome', 2.1, { selected: false, note: 'Quit Google Chrome first' }), item('browser', 'Firefox', 0.4),
  item('app', 'Visual Studio Code', 0.69), item('app', 'Slack', 0.31),
  item('developer', 'uv', 2.2), item('developer', 'Gradle', 0.71), item('developer', 'Maven', 1.1, review),
  item('ai', 'Cursor', 1.1, { rule: 'cursor-cache' }), item('ai', 'Codex', 0.2, { rule: 'codex-cache' }), item('ai', 'Work-site', 0.3, { ...review, owner: 'Claude Code', rule: 'claude-code-sessions' }), item('ai', '2026-08', 0.2, { ...review, owner: 'Codex', rule: 'codex-sessions' }), item('ai', 'fix-login', 0.4, { ...review, owner: 'Codex', rule: 'codex-worktrees', note: 'Everything in it is saved on a branch' }), item('ai', 'new-api', 0.3, { safety: 'risky', selected: false, owner: 'Codex', rule: 'codex-worktrees', note: 'Has uncommitted changes' }),
  item('system', 'App logs', 0.12), item('installer', 'Figma.dmg', 0.4, { owner: 'Downloads' }), item('leftover', 'dev.old.App', 0.42, review),
  item('privacy', 'Google Chrome history', 0.09, review), item('personal', 'Android emulators', 4.9, { safety: 'risky', selected: false }),
]
const nm = () => [['Work/shop', 1.4, 2], ['Work/falcon', 1.4, 1], ['Work/site', 1.2, 40], ['Work/api', 0.6, 130]].map(([n, s, d]) => item('node_modules', n, s, { modified: now - 86400 * d, owner: 'node_modules', note: d < 7 ? 'Worked on this week' : null, paths: [`/Users/sample/${n}/node_modules`] }))
let settings = { protected: ['/Users/sample/Work/keep'], projectRoots: ['/Users/sample'], includeNodeModules: true, name: 'Sam', quickUninstall: false, hideAi: false, pinned: ['node'], permanent: false, snapshotBefore: false, schedule: 'off', sidebarCollapsed: new URLSearchParams(location.search).has('small'), theme: new URLSearchParams(location.search).get('theme') ?? 'system' }
const node = (name, gb, dir = true, o = {}) => ({ locked: ['Library', 'Desktop', 'Pictures', 'Movies', 'Downloads'].includes(name), path: `/Users/sample/${name}`, name, dir, size: gb * G, growth: null, note: null, ...o })
const nodes = [node('Library', 69, true, { growth: 2 * G }), node('Desktop', 21), node('.android', 4.9), node('Pictures', 4.3), node('.cache', 3.9), node('.local', 3.1), node('.cursor', 2.7), node('Movies', 2.2), node('dump.sql', 1.4, false), node('Downloads', 1.1), node('a.txt', 0.02, false)]
const t = () => Math.random()
const calls = {
  overview: () => ({ brand, platform: 'macos', diskFree: 2.3 * G + cleared, diskTotal: 245 * G, fullDiskAccess: new URLSearchParams(location.search).has('full'), home: '/Users/sample', trash: 1.2 * G, ruleCount: 107, scanNow: false }),
  get_settings: () => settings, save_settings: ({ new: n }) => { settings = n },
  scan_clean: async ({ nodeModules }) => { const a = [...all(), ...(nodeModules ? nm() : [])]; for (const g of new Set(a.map((i) => i.group))) { await wait(80); subs.scan?.({ group: g, items: a.filter((i) => i.group === g) }) } },
  scan_projects: ({ nodeOnly }) => nodeOnly ? nm() : [...nm(), ...[['engine', 0.9, 'target', 100], ['shop', 0.5, '.next', 2], ['ml', 0.4, '.venv', 220]].map(([n, s, o, d]) => item('project', n, s, { owner: o, modified: now - 86400 * d, paths: [`/Users/sample/Work/${n}/${o}`] }))],
  scan_files: ({ duplicates }) => duplicates ? ['a', 'a', 'b', 'b'].map((s, n) => item('duplicate', `photo-${s}${n}.mov`, 0.5, { ...review, set: s, owner: 'Downloads' })) : [['holiday.mov', 4, 400], ['backup.zip', 1.2, 120], ['dump.sql', 0.9, 20], ['talk.mp4', 0.6, 60]].map(([n, s, d]) => item('large', n, s, { ...review, owner: 'Movies', modified: now - d * 86400, note: d > 180 ? 'Not opened in 6 months' : null })),
  remove: async ({ ids, permanent, dryRun }) => {
    await wait(300)
    const list = ids.map((i) => made.get(i)), freed = list.reduce((a, i) => a + i.size, 0)
    if (!dryRun && permanent) cleared += freed
    return { run: 'r1', dryRun, permanent, removed: dryRun ? 0 : ids.length, freed, cleanedIds: dryRun ? [] : ids, problems: [], paths: list.flatMap((i) => i.paths) }
  },
  undo: () => ({ restored: 3, failed: [] }), empty_trash: () => 1.2 * G,
  get_history: () => [{ id: 'a', run: 'r1', time: now - 5000, name: 'uv', path: '/Users/sample/.cache/uv', size: 2.2 * G, action: 'trash', error: null, restored: false }],
  list_apps: () => [['IntelliJ IDEA', 4.4], ['Docker', 2.2], ['Google Chrome', 1.6], ['Figma', 0.5], ['Slack', 0.4], ['Notion', 0.27]].map(([name, s]) => ({ id: name, name, version: '4.2', bundleId: 'x', size: s * G, lastUsed: now - 86400 * 90, growth: name === 'Docker' ? 3e8 : null, publisher: '', path: `/Applications/${name}.app` })),
  list_tools: () => [['Claude Code', 'npm', true, 0.34, 0.4, 0], ['OpenClaw', 'npm', true, 0.67, 0.88, 40], ['Gemini CLI', 'npm', true, 0.51, 0.01, 75], ['Codex', 'brew', true, 0.38, 0.47, 1], ['Qwen Code', 'gone', true, 0, 0.12, 120], ['openjdk@21', 'brew', false, 0.35, 0, null], ['mysql', 'brew', false, 0.31, 0, null], ['prisma', 'npm', false, 0.14, 0, null]].map(([name, source, ai, s, d, u]) => ({ id: 't' + name, name, source, ai, version: source === 'gone' ? '' : '2.1.0', path: '', size: s * G, dataSize: d * G, lastUsed: u == null ? null : now - u * 86400 })),
  tool_parts: ({ id }) => [item('tool', '.' + id, 0.4, { what: 'Sessions, settings and sign-in', ...review })], uninstall_tool: () => null,
  bluetooth: () => [{ name: 'Sam’s headphones', kind: 'Headphones', levels: [['Left', 80], ['Right', 76]] }],
  traffic: () => [['Google Chrome', 2.1e6, 1.2e5], ['zoom.us', 4e5, 3.5e5], ['Slack', 3e4, 8e3]].map(([name, down, up]) => ({ name, down: down * (0.5 + t()), up })),
  speed_test: async () => { await wait(1500); return { down: 212e6, up: 48e6, latencyMs: 14 } }, low_latency: () => false,
  app_icon: () => null, app_parts: ({ id }) => [['The app itself', 2.2, `/Applications/${id}.app`], ['App data', 0.31, `/Users/sample/Library/Application Support/${id}`], ['Cache', 0.12, `/Users/sample/Library/Caches/${id}`], ['Preferences', 0.00001, `/Users/sample/Library/Preferences/${id.toLowerCase()}.plist`]].map(([what, s, p]) => item('uninstall', what, s, { what, paths: [p] })),
  check_updates: () => [{ id: 'git', name: 'git', current: '2.50', latest: '2.52', source: 'brew', direct: true }],
  list_startup: () => [{ id: 's', label: 'com.google.keystone.agent', program: '/Users/sample/Library/Google/GoogleSoftwareUpdate/agent', scope: 'user', enabled: true, broken: true, removable: true }],
  list_tasks: () => [{ id: 'a', group: 'system', name: 'Refresh Quick Look', what: 'Fixes missing previews.', admin: false, selected: true, skip: null }, { id: 'b', group: 'system', name: 'Clear the DNS cache', what: 'Helps when a site has moved.', admin: true, selected: true, skip: null }, { id: 'c', group: 'developer', name: 'Docker: remove unused build cache', what: '', admin: false, selected: false, skip: "Docker isn't running" }],
  run_tasks: ({ ids }) => ids.map((id) => ({ id, ok: true, message: 'Done' })), list_snapshots: () => ['2026-12-19-101010'],
  map_scan: () => ({ root: '/Users/sample', total: 115 * G, previousTime: now - 86400 * 7, nodes }), map_list: () => nodes.slice(2), map_pick: ({ nodes }) => nodes.map((p) => item('map', p, 1)),
  live: () => ({ host: '', os: 'macOS 15.7', chip: 'Apple M2', uptime: 190000, cpu: 20 + t() * 30, cores: Array.from({ length: 8 }, () => t() * 90), memoryUsed: (9 + t()) * G, memoryTotal: 17.2 * G, swapUsed: 2.1 * G, diskFree: 2.3 * G + cleared, diskTotal: 245 * G, readRate: t() * 5e7, writeRate: t() * 3e7, downRate: t() * 4e6, upRate: t() * 5e5, temperature: 52, maxMhz: 3490, fans: [1830], watts: 11 + t() * 4, gpu: 14, battery: { percent: 81, charging: true, cycles: 210, health: 91 }, processes: ['Google Chrome', 'Cursor', 'WindowServer', 'node'].map((name) => ({ name, path: '', cpu: t() * 12, memory: t() * 3 * G })) }),
}
export async function call(name, args) { await wait(60); return structuredClone(await calls[name]?.(args ?? {})) ?? null }
