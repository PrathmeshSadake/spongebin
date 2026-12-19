<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bars from '../parts/Bars.svelte'
  import Bones from '../parts/Bones.svelte'
  import Icon from '../parts/Icon.svelte'
  import { call } from '../lib/api.js'
  import { app, loadApps, quickUninstall, toast } from '../lib/state.svelte.js'
  import { size, sum, ago } from '../lib/fmt.js'
  let { active } = $props()
  let find = $state('')
  let sort = $state('size')
  const win = $derived(app.info.platform === 'windows')
  const list = $derived(app.apps ?? [])
  const wait = $derived(!app.apps)
  const shown = $derived(list.filter((a) => a.name.toLowerCase().includes(find.toLowerCase()))
    .toSorted((a, b) => sort === 'name' ? a.name.localeCompare(b.name) : sort === 'used' ? (a.lastUsed ?? Infinity) - (b.lastUsed ?? Infinity) || b.size - a.size : b.size - a.size))
  const big = $derived(list.filter((a) => a.size > 1e9))
  const top = $derived(Math.max(1, ...list.map((a) => a.size)))
  $effect(() => { if (active && !app.apps) loadApps() })
</script>

<div class="view">
  <Head title="Apps">Uninstall an app together with the files it leaves behind.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Installed" value={wait ? null : list.length} unit="apps" note={wait ? 'Measuring your apps…' : "Built-in apps aren't listed"} />
      <Stat label="Space used" value={wait ? null : size(sum(list))} note="Apps only, without their data" />
      <Stat label="Over 1 GB" value={wait ? null : big.length} unit="apps" note={wait ? '' : `${size(sum(big))} together`} />
    </div>
    <Bars title="Largest apps" rows={list.slice(0, 5).map((a) => ({ key: a.id, label: a.name, value: a.size }))} loading={wait} />
    <div class="sect"><h2 class="grow">All apps</h2>
      <input type="search" placeholder="Find an app" aria-label="Find an app" bind:value={find} />
      <select bind:value={sort} aria-label="Sort by"><option value="size">Largest first</option>{#if !win}<option value="used">Longest unused first</option>{/if}<option value="name">By name</option></select></div>
    {#if wait}<Bones text="Measuring your apps…" />
    {:else}<div class="cards">
      {#each shown as a (a.id)}
        <article>
          {#if app.icons[a.id]}<img src={app.icons[a.id]} width="52" height="52" alt="" />{:else}<span class="noicon" aria-hidden="true">{a.name[0]}</span>{/if}
          <div class="grow">
            <h3 class="cut" title={a.name}>{a.name}</h3>
            <div class="hint cut">{a.version ? `Version ${a.version}` : ' '}</div>
            <div class="hint cut">{win ? a.publisher : a.lastUsed ? `Opened ${ago(a.lastUsed)}` : 'No last-opened date'}</div>
            <div class="weight"><span class="bar"><i class="take" style:width="{Math.max(2, (a.size / top) * 100)}%"></i></span><b class="num">{a.size ? size(a.size) : '–'}</b></div>
            {#if a.growth > 5e6}<div class="hint">Grew by {size(a.growth)} since an earlier scan</div>{/if}
          </div>
          <div class="acts">
            <button class="ico" title={`Uninstall ${a.name}`} aria-label={`Uninstall ${a.name}`} disabled={!!app.busy.uninstall} onclick={() => (app.settings.quickUninstall && !win ? quickUninstall(a) : (app.uninstall = a))}>{#if app.busy.uninstall === a.id}<span class="spin"></span>{:else}<Icon name="clean" />{/if}</button>
            {#if !win}<button class="ico plain" title="Show in Finder" aria-label={`Show ${a.name} in Finder`} onclick={() => call('reveal', { path: a.path }).catch((e) => toast(e, true))}><Icon name="eye" /></button>{/if}
          </div>
        </article>
      {:else}<div class="panel"><div class="row">No app matches “{find}”.</div></div>{/each}</div>{/if}
  </div>
</div>

<style>
  article { background: var(--card); border-radius: 24px; padding: 18px 18px 18px 20px; display: flex; gap: 16px; align-items: center; min-width: 0; }
  h3 { font: 650 15px/1.35 var(--title); letter-spacing: -0.01em; }
  img, .noicon { flex: none; width: 52px; height: 52px; }
  .noicon { border-radius: 14px; background: var(--oat); display: grid; place-items: center; font: 700 20px var(--title); }
  .weight { display: flex; gap: 12px; align-items: center; margin-top: 8px; }
  .weight .bar { flex: 1; height: 6px; }
  .acts { display: grid; gap: 6px; }
  .ico { padding: 10px; min-height: 0; border-radius: 50%; }
  .plain { background: none; color: var(--ink2); }
</style>
