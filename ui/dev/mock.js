// Sample data for working on the interface in a browser. Nothing here touches the disk.
import brand from '../../brand.json'
const G = 1e9, now = Date.now() / 1000
const wait = (ms) => new Promise((r) => setTimeout(r, ms))
const subs = {}
export const on = async (n, f) => { subs[n] = f }
let id = 0
const item = (group, name, gb, o = {}) => ({ id: `i${id++}`, group, name, owner: name, what: 'What this folder is.', rebuild: 'What happens after it is removed.', safety: 'safe', paths: [`/Users/sample/Library/Caches/${name}`], contentsOnly: false, minAgeDays: 0, size: gb * G, modified: now - 86400 * 20, selected: true, note: null, set: null, copies: [], ...o })
const review = { safety: 'review', selected: false }
const all = () => [
  item('browser', 'Google Chrome', 2.1, { selected: false, note: 'Quit Google Chrome first' }), item('browser', 'Firefox', 0.4),
  item('app', 'Visual Studio Code', 0.69), item('app', 'Slack', 0.31),
  item('developer', 'uv', 2.2), item('developer', 'Gradle', 0.71), item('developer', 'Maven', 1.1, review),
  item('ai', 'Cursor', 1.1), item('ai', 'Work-site', 0.3, { ...review, owner: 'Claude Code' }),
  item('system', 'App logs', 0.12), item('installer', 'Figma.dmg', 0.4, { owner: 'Downloads' }), item('leftover', 'dev.old.App', 0.42, review),
  item('privacy', 'Google Chrome history', 0.09, review), item('personal', 'Android emulators', 4.9, { safety: 'risky', selected: false }),
]
const nm = () => [['Work/shop', 1.4], ['Work/falcon', 1.4, 'Worked on this week'], ['Work/site', 1.2], ['Work/api', 0.6]].map(([n, s, note]) => item('node_modules', n, s, { owner: 'node_modules', note: note ?? null, paths: [`/Users/sample/${n}/node_modules`] }))
let settings = { protected: ['/Users/sample/Work/keep'], projectRoots: ['/Users/sample'], includeNodeModules: true, permanent: false, snapshotBefore: false, schedule: 'off', language: 'en', theme: new URLSearchParams(location.search).get('theme') ?? 'system' }
const node = (name, gb, dir = true, o = {}) => ({ path: `/Users/sample/${name}`, name, dir, size: gb * G, growth: null, note: null, ...o })
const nodes = [node('Library', 69, true, { growth: 2 * G }), node('Desktop', 21), node('.android', 4.9), node('Pictures', 4.3), node('.cache', 3.9), node('.local', 3.1), node('.cursor', 2.7), node('Movies', 2.2), node('dump.sql', 1.4, false), node('Downloads', 1.1), node('a.txt', 0.02, false)]
const t = () => Math.random()
const calls = {
  overview: () => ({ brand, platform: 'macos', diskFree: 2.3 * G, diskTotal: 245 * G, fullDiskAccess: false, home: '/Users/sample', trash: 1.2 * G, ruleCount: 107, scanNow: false }),
  get_settings: () => settings, save_settings: ({ new: n }) => { settings = n },
  scan_clean: async ({ nodeModules }) => { const a = [...all(), ...(nodeModules ? nm() : [])]; for (const g of new Set(a.map((i) => i.group))) { await wait(80); subs.scan?.({ group: g, items: a.filter((i) => i.group === g) }) } },
  scan_projects: ({ nodeOnly }) => nodeOnly ? nm() : [...nm(), item('project', 'Work/engine', 0.9, { owner: 'target' })],
  scan_files: ({ duplicates }) => duplicates ? ['a', 'a', 'b', 'b'].map((s, n) => item('duplicate', `photo-${s}${n}.mov`, 0.5, { ...review, set: s, owner: 'Downloads' })) : [item('large', 'holiday.mov', 4, { ...review, owner: 'Movies', note: 'Not opened in 6 months' })],
  remove: async ({ ids, permanent, dryRun }) => { await wait(300); return { run: 'r1', dryRun, permanent, removed: dryRun ? 0 : ids.length, freed: 14.2 * G, cleanedIds: dryRun ? [] : ids, problems: [], paths: ids.map((i) => `/Users/sample/Library/Caches/${i}`) } },
  undo: () => ({ restored: 3, failed: [] }), empty_trash: () => 1.2 * G,
  get_history: () => [{ id: 'a', run: 'r1', time: now - 5000, name: 'uv', path: '/Users/sample/.cache/uv', size: 2.2 * G, action: 'trash', error: null, restored: false }],
  list_apps: () => [['Docker', 2.1], ['Figma', 0.5], ['Slack', 0.4]].map(([name, s]) => ({ id: name, name, version: '4.2', bundleId: 'x', size: s * G, lastUsed: now - 86400 * 90, publisher: '', path: `/Applications/${name}.app` })),
  app_icon: () => null, app_parts: ({ id }) => [item('uninstall', id, 0.5), item('uninstall', 'com.x.plist', 0.001)],
  check_updates: () => [{ id: 'git', name: 'git', current: '2.50', latest: '2.52', source: 'brew', direct: true }],
  list_startup: () => [{ id: 's', label: 'com.google.keystone.agent', program: '/Users/sample/Library/Google/GoogleSoftwareUpdate/agent', scope: 'user', enabled: true, broken: true, removable: true }],
  list_tasks: () => [{ id: 'a', group: 'system', name: 'Refresh Quick Look', what: 'Fixes missing previews.', admin: false, selected: true, skip: null }, { id: 'b', group: 'system', name: 'Clear the DNS cache', what: 'Helps when a site has moved.', admin: true, selected: true, skip: null }, { id: 'c', group: 'developer', name: 'Docker: remove unused build cache', what: '', admin: false, selected: false, skip: "Docker isn't running" }],
  run_tasks: ({ ids }) => ids.map((id) => ({ id, ok: true, message: 'Done' })), list_snapshots: () => ['2026-12-19-101010'],
  map_scan: () => ({ root: '/Users/sample', total: 115 * G, previousTime: now - 86400 * 7, nodes }), map_list: () => nodes.slice(2), map_pick: ({ nodes }) => nodes.map((p) => item('map', p, 1)),
  live: () => ({ host: '', os: 'macOS 15.7', chip: 'Apple M2', uptime: 190000, cpu: 20 + t() * 30, cores: Array.from({ length: 8 }, () => t() * 90), memoryUsed: (9 + t()) * G, memoryTotal: 17.2 * G, swapUsed: 2.1 * G, diskFree: 2.3 * G, diskTotal: 245 * G, readRate: t() * 5e7, writeRate: t() * 3e7, downRate: t() * 4e6, upRate: t() * 5e5, temperature: 52, gpu: 14, battery: { percent: 81, charging: true, cycles: 210, health: 91 }, processes: ['Google Chrome', 'Cursor', 'WindowServer', 'node'].map((name) => ({ name, cpu: t() * 12, memory: t() * 3 * G })) }),
}
export async function call(name, args) { await wait(60); return structuredClone(await calls[name]?.(args ?? {})) ?? null }
