<script>
  // Tabs of the current section on the left, live readings and the theme button on the right.
  import Icon from './Icon.svelte'
  import { app, saveSettings } from '../lib/state.svelte.js'
  import { look } from '../lib/look.svelte.js'
  import { sectionOf } from '../lib/nav.js'
  import { size } from '../lib/fmt.js'
  const tabs = $derived(sectionOf(app.view).tabs.filter(([id]) => id !== 'ai' || !app.settings.hideAi))
  const s = $derived(app.live)
  const mem = $derived(s ? (s.memoryUsed / s.memoryTotal) * 100 : 0)
  const bat = $derived(s?.battery)
  const dark = $derived(look.dark)
  const other = $derived(dark ? 'light' : 'dark')
</script>

<header data-tauri-drag-region>
  {#if tabs.length > 1}<div class="tabs" role="group" aria-label="Pages in this section">{#each tabs as [id, label]}<button aria-pressed={app.view === id} onclick={() => (app.view = id)}>{label}</button>{/each}</div>{/if}
  <span class="grow" data-tauri-drag-region></span>
  {#if s}
    <button class="live" title={`Processor ${s.cpu.toFixed(0)}%, memory ${size(s.memoryUsed)} of ${size(s.memoryTotal)}. Open Health.`} onclick={() => (app.view = 'status')}>
      <span class="r"><span class="lab">CPU</span><span class="meter"><i style:width="{Math.max(6, s.cpu)}%"></i></span><span class="num n">{s.cpu.toFixed(0)}%</span></span>
      <span class="r"><span class="lab">Memory</span><span class="meter"><i style:width="{mem}%"></i></span><span class="num n">{mem.toFixed(0)}%</span></span>
      {#if bat}<span class="r"><svg width="27" height="14" viewBox="0 0 27 14" role="img" aria-label={bat.charging ? 'Battery, charging' : 'Battery'}>
        <rect width="23" height="14" rx="4.5" fill="var(--unticked)" /><rect x="24.500" y="4.500" width="2.500" height="5" rx="1.200" fill="var(--unticked)" />
        <rect x="2" y="2" width={Math.max(3, (bat.percent / 100) * 19)} height="10" rx="2.800" fill="var(--ink)" />
        {#if bat.charging}<path d="M12.800 1.800L8 7.800h3.200l-1 4.400L15 6.200h-3.200z" fill="var(--clay)" stroke="var(--page)" stroke-width="1" stroke-linejoin="round" />{/if}</svg>
        <span class="num n">{bat.percent.toFixed(0)}%</span></span>{/if}
    </button>
  {/if}
  <button class="theme" title={`Switch to ${other} mode`} aria-label={`Switch to ${other} mode`} onclick={() => saveSettings({ theme: other })}><Icon name={dark ? 'sun' : 'moon'} /></button>
</header>

<style>
  header { display: flex; align-items: center; gap: 8px; padding: 18px 40px 0; flex: none; }
  .tabs { margin-left: -14px; gap: 2px; }
  .tabs button { white-space: nowrap; }
  .live { display: flex; gap: 18px; align-items: center; min-height: 38px; padding: 8px 16px; font-weight: 500; font-size: 12px; }
  .r { display: flex; align-items: center; gap: 7px; }
  .lab { color: var(--ink2); }
  .meter { width: 34px; height: 6px; border-radius: 3px; background: var(--unticked); overflow: hidden; }
  .meter i { display: block; height: 100%; border-radius: 3px; background: var(--ink); transition: width 0.4s; }
  .n { min-width: 29px; text-align: right; }
  .theme { padding: 10px; min-height: 38px; }
  @media (max-width: 1080px) { .meter { display: none; } }
</style>
