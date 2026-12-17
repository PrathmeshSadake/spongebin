import { invoke as tauriInvoke } from '@tauri-apps/api/core'
import { listen as tauriListen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open } from '@tauri-apps/plugin-dialog'

// `npm run ui:dev` in a plain browser shows sample data. The shipped app never includes it.
const mock = import.meta.env.DEV && !window.__TAURI_INTERNALS__ ? await import('../dev/mock.js') : null

export const call = (name, args) => (mock ? mock.call(name, args) : tauriInvoke(name, args))
export const on = (name, fn) => (mock ? mock.on(name, fn) : tauriListen(name, (e) => fn(e.payload)))
// Keeps the title bar and system dialogs in step with the app's theme.
export const windowTheme = (theme) => (mock ? null : getCurrentWindow().setTheme(theme).catch(() => {}))
export const pickFolder = () => (mock ? Promise.resolve('/Users/sample/Work') : open({ directory: true }))
