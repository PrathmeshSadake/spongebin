import { app } from './state.svelte.js'

const query = matchMedia('(prefers-color-scheme: dark)')
let system = $state(query.matches)
query.addEventListener('change', () => (system = query.matches))

/** Whether the app is showing its dark theme, whichever way that was chosen. */
export const look = {
  get dark() { const t = app.settings?.theme; return t === 'dark' || (t !== 'light' && system) },
}
