import { call, on } from './api.js'
import { size } from './fmt.js'

export const app = $state({
  info: null,
  settings: null,
  view: 'clean',
  // Clean up
  scanning: false,
  scanned: null, // time of the last finished scan
  groupsDone: [],
  items: [],
  nmBusy: false,
  // Other pages. null = not loaded yet
  projects: null,
  large: null,
  duplicates: null,
  apps: null,
  tools: null,
  snapshots: [],
  icons: {},
  map: null,
  mapFiles: 0,
  busy: {},
  // Live readings
  live: null,
  log: { cpu: [], mem: [], down: [], up: [], write: [] },
  // { items, title } while the confirm sheet is open
  confirm: null,
  // the app being uninstalled, while its sheet is open
  uninstall: null,
  toast: null,
})

let timer
/** `action` is an optional { label, run } button. */
export function toast(text, bad = false, action = null) {
  app.toast = { text: String(text), bad, action }
  clearTimeout(timer)
  timer = setTimeout(() => (app.toast = null), bad || action ? 9000 : 4000)
}

export async function refresh() {
  app.info = await call('overview')
}

export async function saveSettings(patch) {
  const next = { ...$state.snapshot(app.settings), ...patch }
  try {
    await call('save_settings', { new: next })
    app.settings = next
    return true
  } catch (e) {
    toast(e, true)
    return false
  }
}

export async function scan() {
  if (app.scanning) return
  Object.assign(app, { scanning: true, items: [], groupsDone: [] })
  try {
    await call('scan_clean', { nodeModules: app.settings.includeNodeModules })
  } catch (e) {
    toast(e, true)
  }
  app.snapshots = await call('list_snapshots').catch(() => [])
  app.scanned = Date.now() / 1000
  app.scanning = false
  await refresh()
}

/** Runs one loader at a time per page, and keeps the old result on screen until the new one is in. */
async function load(key, work) {
  if (app.busy[key]) return
  app.busy[key] = true
  try {
    app[key] = await work()
  } catch (e) {
    toast(e, true)
    app[key] ??= key === 'map' ? null : []
  }
  app.busy[key] = false
}
export const loadProjects = () => load('projects', () => call('scan_projects', { nodeOnly: false }))
export const loadLarge = () => load('large', () => call('scan_files', { duplicates: false }))
export const loadDuplicates = () => load('duplicates', () => call('scan_files', { duplicates: true }))
export const loadTools = () => load('tools', () => call('list_tools'))
export const loadMap = (root = null) => load('map', () => call('map_scan', { root }))
export const loadApps = () => load('apps', async () => {
  const list = await call('list_apps')
  ;(async () => { for (const a of list) if (!(a.id in app.icons)) app.icons[a.id] = await call('app_icon', { id: a.id }) })()
  return list
})

/** The node_modules box. Looks for them only when it's ticked. */
export async function toggleNodeModules(want) {
  if (!(await saveSettings({ includeNodeModules: want }))) return
  app.items = app.items.filter((i) => i.group !== 'node_modules')
  if (!want || !app.scanned || app.scanning) return
  app.nmBusy = true
  try {
    const found = await call('scan_projects', { nodeOnly: true })
    if (app.settings.includeNodeModules) app.items = [...app.items.filter((i) => i.group !== 'node_modules'), ...found]
  } catch (e) {
    toast(e, true)
  }
  app.nmBusy = false
}

/** Takes removed items off every page that lists them. */
export function forget(ids) {
  for (const k of ['items', 'projects', 'large', 'duplicates']) if (app[k]) app[k] = app[k].filter((i) => !ids.has(i.id))
}

/** Opens the confirm sheet. Resolves with the ids that were removed. */
export function confirmRemoval(items, options = {}) {
  return new Promise((resolve) => {
    app.confirm = {
      items: $state.snapshot(items), ...options,
      close: (ids) => { app.confirm = null; const gone = new Set(ids); forget(gone); resolve(gone); refresh() },
    }
  })
}

export async function protect(item) {
  const add = item.paths.filter((p) => !app.settings.protected.includes(p))
  if (await saveSettings({ protected: [...app.settings.protected, ...add] })) {
    forget(new Set([item.id]))
    toast(`${item.name} is protected. Change this in Settings.`)
  }
}

/** Removes an app with the files that are certainly its own, straight from the list. */
export async function quickUninstall(a) {
  if (app.busy.uninstall) return
  app.busy.uninstall = a.id
  try {
    const parts = await call('app_parts', { id: a.id })
    if (parts[0]?.note) { app.uninstall = a; return } // open, or shares data with another copy: ask after all
    const r = await call('remove', { ids: parts.filter((p) => p.selected).map((p) => p.id), permanent: false, dryRun: false })
    if (!r.cleanedIds.includes(parts[0].id)) toast(`${a.name} wasn't uninstalled: ${r.problems[0]?.reason ?? 'nothing was removed'}`, true)
    else toast(`${a.name} moved to the Trash, ${size(r.freed)}`, false, { label: 'Put back', run: async () => { try { await call('undo', { run: r.run }) } catch (e) { toast(e, true) } loadApps() } })
  } catch (e) {
    toast(e, true)
  } finally {
    app.busy.uninstall = null
    loadApps()
    refresh()
  }
}

/** Readings every two seconds while the window is visible, so the graphs already have a line in them. */
async function watch() {
  let last = 0
  for (;;) {
    if (document.visibilityState === 'visible' || !app.live) {
      try {
        const s = await call('live')
        const gap = Date.now() - last > 6000
        const add = (k, v) => { app.log[k] = gap ? [v] : [...app.log[k].slice(-29), v] }
        add('cpu', s.cpu); add('mem', s.memoryUsed); add('down', s.downRate); add('up', s.upRate); add('write', s.writeRate)
        app.live = s
        last = Date.now()
      } catch {}
    }
    await new Promise((r) => setTimeout(r, 2000))
  }
}

export async function start() {
  await on('scan', ({ group, items }) => {
    app.items = [...app.items.filter((i) => i.group !== group), ...items]
    app.groupsDone.push(group)
  })
  await on('map', (n) => (app.mapFiles = n))
  await on('notice', (text) => toast(text))
  await on('go', (view) => (app.view = view))
  await on('scan-now', () => { app.view = 'clean'; scan() })
  await refresh()
  try {
    app.settings = await call('get_settings')
  } catch (e) {
    toast(e, true)
    return
  }
  watch()
  // One after another, so the pages are filled by the time they're opened without working the disk all at once.
  await scan()
  await loadProjects()
  await loadApps()
  await loadTools()
  if (!app.map) await loadMap()
  if (!app.large) await loadLarge()
}
