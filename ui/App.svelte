<script>
  import { app, start, toast, saveSettings } from './lib/state.svelte.js'
  import { windowTheme } from './lib/api.js'
  import { sections, sectionOf } from './lib/nav.js'
  import { size } from './lib/fmt.js'
  import Icon from './parts/Icon.svelte'
  import * as logo from './lib/logo.js'
  import { look } from './lib/look.svelte.js'
  import Uninstall from './parts/Uninstall.svelte'
  import TopBar from './parts/TopBar.svelte'
  import Confirm from './parts/Confirm.svelte'
  import Clean from './views/Clean.svelte'
  import Projects from './views/Projects.svelte'
  import History from './views/History.svelte'
  import Apps from './views/Apps.svelte'
  import Updates from './views/Updates.svelte'
  import Startup from './views/Startup.svelte'
  import Map from './views/Map.svelte'
  import Large from './views/Large.svelte'
  import Duplicates from './views/Duplicates.svelte'
  import Status from './views/Status.svelte'
  import Care from './views/Care.svelte'
  import AiTools from './views/AiTools.svelte'
  import Tools from './views/Tools.svelte'
  import Network from './views/Network.svelte'
  import Settings from './views/Settings.svelte'

  const views = { clean: Clean, projects: Projects, ai: AiTools, tools: Tools, network: Network, history: History, apps: Apps, updates: Updates, startup: Startup, map: Map, large: Large, duplicates: Duplicates, status: Status, care: Care, settings: Settings }
  // Pages keep their place while you look at another one, and each section reopens on its last tab.
  let seen = $state(['clean'])
  const lastTab = {}
  const here = $derived(sectionOf(app.view))
  $effect(() => { if (!seen.includes(app.view)) seen.push(app.view); lastTab[here.id] = app.view })
  const go = (s) => { if (s.id !== here.id) app.view = lastTab[s.id] ?? s.tabs[0][0] }

  const small = $derived(!!app.settings?.sidebarCollapsed)
  const fold = () => saveSettings({ sidebarCollapsed: !small })
  const free = $derived(app.live?.diskFree ?? app.info?.diskFree ?? 0)
  const total = $derived(app.info?.diskTotal || 1)
  $effect(() => {
    const th = app.settings?.theme
    if (th && th !== 'system') document.documentElement.dataset.theme = th
    else delete document.documentElement.dataset.theme
    if (th) windowTheme(th === 'system' ? null : th)
  })
  start().catch((e) => toast(e, true))
  function keys(e) {
    if (!(e.metaKey || e.ctrlKey)) return
    const n = e.key === ',' ? 5 : Number(e.key)
    if (n >= 1 && n <= 5) { go(sections[n - 1]); e.preventDefault() }
    if (e.key === 'b') { fold(); e.preventDefault() }
  }
</script>

<svelte:window onkeydown={keys} />
<div class="app" class:mac={app.info?.platform === 'macos'} class:small>
  <nav aria-label="Sections">
    <div class="top" data-tauri-drag-region>
      <img class="logo" src={look.dark ? logo.dark : logo.light} style:width="{small ? 46 : 58}px" style:height="{small ? 46 : 58}px" alt="" />
      {#if !small}<span class="grow" data-tauri-drag-region></span><button class="ico" title="Collapse sidebar" aria-label="Collapse sidebar" onclick={fold}><Icon name="sidebar" /></button>{/if}
    </div>
    {#each sections as s}
      <button class="link-row" aria-current={here.id === s.id ? 'page' : undefined} title={small ? s.label : undefined} aria-label={s.label} onclick={() => go(s)}>
        <Icon name={s.id} />{#if !small}<span>{s.label}</span>{/if}
      </button>
    {/each}
    <span class="grow"></span>
    {#if small}
      <button class="link-row" title="Expand sidebar" aria-label="Expand sidebar" onclick={fold}><Icon name="sidebar" /></button>
    {:else if app.info}
      <div class="disk"><div><b class="num">{size(free)}</b> <span class="muted">free</span></div>
        <div class="bar"><i class="take" style:width="{((total - free) / total) * 100}%"></i></div><span class="hint">of {size(total)}</span></div>
    {/if}
    {#if app.info}<div class="ver">{#if !small}<b>{app.info.brand.name}</b>{/if}<span class="muted num">{small ? '' : 'v'}{app.info.brand.version}</span></div>{/if}
  </nav>
  <main>
    {#if app.info && app.settings}
      <TopBar />
      {#each seen as id (id)}
        {@const View = views[id]}
        <div class="slot" hidden={app.view !== id}><View active={app.view === id} /></div>
      {/each}
    {/if}
  </main>
</div>
{#if app.confirm}{#key app.confirm}<Confirm />{/key}{/if}
{#if app.uninstall}{#key app.uninstall}<Uninstall />{/key}{/if}
{#if app.toast}<div class="toast" role="status">{app.toast.text}{#if app.toast.action}<button class="link" onclick={() => { const a = app.toast.action; app.toast = null; a.run() }}>{app.toast.action.label}</button>{/if}<button class="link" onclick={() => (app.toast = null)}>Close</button></div>{/if}

<style>
  .app { display: grid; grid-template-columns: 212px minmax(0, 1fr); height: 100%; }
  .app.small { grid-template-columns: 84px minmax(0, 1fr); }
  nav { background: var(--side); padding: 18px 12px 16px; display: flex; flex-direction: column; gap: 4px; }
  .mac nav { padding-top: 48px; }
  .top { display: flex; align-items: center; gap: 10px; padding: 0 0 20px 8px; }
  .small .top { justify-content: center; padding-left: 0; }
  .logo { object-fit: contain; object-position: left center; }
  .small .logo { object-position: center; }
  .ico { background: none; padding: 7px; min-height: 0; color: var(--ink2); border-radius: 9px; }
  .link-row { display: flex; align-items: center; gap: 12px; background: none; padding: 9px 12px; min-height: 40px; color: var(--ink2); font-weight: 500; }
  .small .link-row { justify-content: center; padding-inline: 0; }
  .link-row:hover:not(:disabled) { color: var(--ink); }
  .link-row[aria-current], .link-row[aria-current]:hover:not(:disabled) { background: var(--card); color: var(--ink); font-weight: 600; }
  .disk { display: grid; gap: 7px; padding: 14px; border-radius: 16px; background: var(--soft); }
  .disk .bar { height: 7px; }
  main { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
  .slot { flex: 1; min-height: 0; }
  .slot[hidden] { display: none; }
  .ver { display: flex; gap: 6px; padding: 12px 8px 0; font-size: 12px; }
  .small .ver { justify-content: center; padding-inline: 0; }
  .toast { position: fixed; bottom: 84px; left: 50%; transform: translateX(-50%); background: var(--ink); color: var(--page); border-radius: 16px; padding: 12px 20px; max-width: 70vw; display: flex; gap: 16px; align-items: center; z-index: 10; }
  .toast button { color: inherit; }
</style>
