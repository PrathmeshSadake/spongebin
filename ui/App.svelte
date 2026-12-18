<script>
  import { app, start, toast, saveSettings } from './lib/state.svelte.js'
  import { t } from './lib/i18n.js'
  import { windowTheme } from './lib/api.js'
  import Confirm from './parts/Confirm.svelte'
  import Clean from './views/Clean.svelte'
  import Projects from './views/Projects.svelte'
  import Apps from './views/Apps.svelte'
  import Map from './views/Map.svelte'
  import Files from './views/Files.svelte'
  import Care from './views/Care.svelte'
  import Status from './views/Status.svelte'
  import History from './views/History.svelte'
  import Settings from './views/Settings.svelte'

  const nav = [
    ['clean', 'Clean', Clean],
    ['projects', 'Projects', Projects],
    ['apps', 'Apps', Apps],
    ['map', 'Disk map', Map],
    ['files', 'Large files', Files],
    ['care', 'Care', Care],
    ['status', 'Status', Status],
    ['history', 'History', History],
    ['settings', 'Settings', Settings],
  ]
  // Screens keep their results while you look at another one.
  let seen = $state(['clean'])
  $effect(() => { if (!seen.includes(app.view)) seen.push(app.view) })
  $effect(() => {
    const th = app.settings?.theme
    if (th && th !== 'system') document.documentElement.dataset.theme = th
    else delete document.documentElement.dataset.theme
    if (th) windowTheme(th === 'system' ? null : th)
    document.documentElement.lang = app.settings?.language ?? 'en'
  })
  start().catch((e) => toast(e, true))
  function keys(e) {
    if (!(e.metaKey || e.ctrlKey)) return
    const n = e.key === ',' ? 9 : Number(e.key)
    if (n >= 1 && n <= 9) { app.view = nav[n - 1][0]; e.preventDefault() }
  }
</script>

<svelte:window onkeydown={keys} />
<div class="app" class:mac={app.info?.platform === 'macos'}>
  <nav aria-label="Sections">
    <div class="brand" data-tauri-drag-region>{app.info?.brand.name ?? ''}</div>
    {#each nav as [id, label]}
      <button aria-current={app.view === id ? 'page' : undefined} onclick={() => (app.view = id)}>
        {t(label)}
      </button>
    {/each}
    {#if app.settings}
      <div class="theme" role="group" aria-label="Appearance">
        {#each [['light', 'Light'], ['dark', 'Dark'], ['system', 'Auto']] as [id, label]}
          <button aria-pressed={app.settings.theme === id} onclick={() => saveSettings({ theme: id })}>{label}</button>
        {/each}
      </div>
    {/if}
  </nav>
  <main>
    <div class="drag" data-tauri-drag-region></div>
    {#if app.info && app.settings}
      {#each nav as [id, , View]}
        {#if seen.includes(id)}<div class="slot" hidden={app.view !== id}><View active={app.view === id} /></div>{/if}
      {/each}
    {/if}
  </main>
</div>
{#if app.confirm}{#key app.confirm}<Confirm />{/key}{/if}
{#if app.toast}<div class="toast" role="status">{app.toast.text}<button class="link" onclick={() => (app.toast = null)}>Close</button></div>{/if}

<style>
  .app { display: grid; grid-template-columns: 188px 1fr; height: 100%; }
  nav { padding: 22px 0 22px 14px; display: flex; flex-direction: column; align-items: flex-start; gap: 2px; }
  .brand { width: 100%; font: 700 12px/1.4 var(--sans); letter-spacing: 0.1em; text-transform: uppercase; padding: 0 12px 22px; }
  .mac .brand { padding-top: 36px; }
  nav button, nav button:hover:not(:disabled) { width: 100%; background: none; text-align: left; padding: 6px 12px; min-height: 34px; font-weight: 400; color: var(--ink2); }
  nav button:hover:not(:disabled) { color: var(--ink); background: var(--soft); }
  nav button[aria-current], nav button[aria-current]:hover:not(:disabled), .theme button[aria-pressed='true'], .theme button[aria-pressed='true']:hover:not(:disabled) { color: var(--ink); background: var(--soft); font-weight: 600; }
  .theme { margin-top: auto; display: flex; gap: 2px; }
  .theme button, .theme button:hover:not(:disabled) { width: auto; font-size: 12px; min-height: 28px; padding: 5px 10px; border-radius: 9px; }
  main { position: relative; min-width: 0; min-height: 0; }
  .slot { height: 100%; }
  .drag { position: absolute; inset: 0 0 auto; height: 24px; z-index: 2; }
  .toast { position: fixed; bottom: 84px; left: 50%; transform: translateX(-50%); background: var(--ink); color: var(--page); border-radius: 16px; padding: 12px 20px; font: 16px/1.4 var(--serif); letter-spacing: 0; max-width: 70vw; display: flex; gap: 16px; align-items: center; z-index: 10; }
  .toast button { color: inherit; }
</style>
