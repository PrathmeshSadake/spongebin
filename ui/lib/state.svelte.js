import { call, on } from './api.js'

export const app = $state({
  info: null,
  settings: null,
  view: 'clean',
  // Clean screen
  scanning: false,
  scanned: false,
  groupsDone: [],
  items: [],
  nmBusy: false,
  // { items, title, permanentOnly } while the confirm sheet is open
  confirm: null,
  toast: null,
})

let timer
export function toast(text, bad = false) {
  app.toast = { text: String(text), bad }
  clearTimeout(timer)
  timer = setTimeout(() => (app.toast = null), bad ? 9000 : 4000)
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
    app.scanned = true
  } catch (e) {
    toast(e, true)
  }
  app.scanning = false
  refresh()
}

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

/** Opens the confirm sheet. Resolves with the ids that were removed. */
export function confirmRemoval(items, options = {}) {
  return new Promise((resolve) => {
    app.confirm = { items: $state.snapshot(items), ...options, close: (ids) => { app.confirm = null; resolve(new Set(ids)); refresh() } }
  })
}

export async function protect(item) {
  const add = item.paths.filter((p) => !app.settings.protected.includes(p))
  if (await saveSettings({ protected: [...app.settings.protected, ...add] })) {
    toast(`${item.name} is protected. Change this in Settings.`)
    return true
  }
}

export async function start() {
  await on('scan', ({ group, items }) => {
    app.items = [...app.items.filter((i) => i.group !== group), ...items]
    app.groupsDone.push(group)
  })
  await on('scan-now', () => { app.view = 'clean'; scan() })
  await refresh()
  try {
    app.settings = await call('get_settings')
  } catch (e) {
    toast(e, true)
    return
  }
  if (app.info.scanNow) scan()
}
