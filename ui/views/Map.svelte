<script>
  import Check from '../parts/Check.svelte'
  import { call, on, pickFolder } from '../lib/api.js'
  import { app, confirmRemoval, toast } from '../lib/state.svelte.js'
  import { layout } from '../lib/treemap.js'
  import { size, count, short, date } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  let info = $state(null)
  let path = $state('')
  let nodes = $state([])
  let busy = $state(false)
  let files = $state(0)
  let mode = $state('map')
  let picked = $state({})
  let w = $state(0), h = $state(0)
  let tip = $state(null)
  $effect(() => { const off = on('map', (n) => (files = n)); return () => off.then((f) => f?.()) })

  const sep = $derived(app.info.platform === 'windows' ? '\\' : '/')
  // Slivers can't be read or clicked, so the smallest share one tile.
  const tiles = $derived.by(() => {
    const total = nodes.reduce((a, n) => a + n.size, 0)
    const big = nodes.filter((n, i) => i < 60 && n.size > total * 0.003)
    const rest = nodes.filter((n) => !big.includes(n))
    const other = rest.reduce((a, n) => a + n.size, 0)
    return layout(other > 0 ? [...big, { name: count(rest.length, 'smaller item'), size: other, rest: true, path: '' }] : big, w, h)
  })
  const crumbs = $derived.by(() => {
    if (!info) return []
    const rel = path.slice(info.root.length).split(sep).filter(Boolean)
    let p = info.root.replace(/[\\/]$/, '')
    return [{ name: info.root === app.info.home ? 'Home' : info.root, path: info.root }, ...rel.map((name) => ({ name, path: (p += sep + name) }))]
  })
  const chosen = $derived(Object.values(picked))

  async function scan(root) {
    busy = true; files = 0; picked = {}
    try { info = await call('map_scan', { root }); nodes = info.nodes; path = info.root } catch (e) { toast(e, true) }
    busy = false
  }
  async function go(p) { try { nodes = await call('map_list', { path: p }); path = p; tip = null } catch (e) { toast(e, true) } }
  const toggle = (n) => { if (picked[n.path]) delete picked[n.path]; else picked[n.path] = $state.snapshot(n) }
  async function remove() {
    try {
      const items = await call('map_pick', { nodes: chosen.map((n) => n.path) })
      const gone = await confirmRemoval(items, { onundo: () => scan(info.root) })
      if (gone.size) { picked = {}; go(path) }
    } catch (e) { toast(e, true) }
  }
  function click(n, e) { if (n.rest) mode = 'list'; else if (e.metaKey || e.ctrlKey || !n.dir) toggle(n); else go(n.path) }
  const growth = (g) => (g == null || Math.abs(g) < 5e6 ? '' : `${g > 0 ? '+' : '−'}${size(Math.abs(g))}`)
</script>

<div class="view">
  <div class="head"><div class="grow"><h1>{t('Disk map')}</h1>{#if info}<p class="muted">{size(info.total)} in {short(info.root, app.info.home)}{info.previousTime ? `. Changes are since ${date(info.previousTime)}.` : ''}</p>{/if}</div>
    {#if info && !busy}
      <button onclick={async () => { const p = await pickFolder(); if (p) scan(p) }}>Choose folder…</button>
      <button onclick={() => scan(app.info.platform === 'windows' ? 'C:\\' : '/')}>Whole disk</button>
      <div class="tabs"><button aria-pressed={mode === 'map'} onclick={() => (mode = 'map')}>Map</button><button aria-pressed={mode === 'list'} onclick={() => (mode = 'list')}>List</button></div>
    {/if}</div>
  {#if busy}<div class="empty"><span class="spin"></span><p class="num">{count(files, 'file')} measured</p></div>
  {:else if !info}<div class="empty"><p>See which folders take the most space, then open them one by one.</p>
    <div class="acts"><button class="primary big" onclick={() => scan(null)}>Map home folder</button><button class="big" onclick={() => scan(app.info.platform === 'windows' ? 'C:\\' : '/')}>Map whole disk</button></div></div>
  {:else}
    <div class="crumbs">{#each crumbs as c, i}{#if i}<span class="muted">/</span>{/if}<button class="link" disabled={c.path === path} onclick={() => go(c.path)}>{c.name}</button>{/each}</div>
    {#if mode === 'map'}
      <div class="mapwrap"><div class="map" bind:clientWidth={w} bind:clientHeight={h} role="group" aria-label="Folders by size">
        {#each tiles as b (b.node.path)}
          <button class="tile" class:file={!b.node.dir} class:sel={picked[b.node.path]} class:tiny={!(b.w > 62 && b.h > 34)} style:left="{b.x}px" style:top="{b.y}px" style:width="{Math.max(1, b.w - 4)}px" style:height="{Math.max(1, b.h - 4)}px"
            aria-label={`${b.node.name}, ${size(b.node.size)}`} onclick={(e) => click(b.node, e)} onmouseenter={() => (tip = b.node)} onfocus={() => (tip = b.node)}>
            {#if b.w > 62 && b.h > 34}<span class="cut">{b.node.name}</span><span class="num">{size(b.node.size)}</span>{/if}
          </button>
        {/each}</div></div>
      <div class="tip"><b class="cut">{tip?.name ?? 'Point at a tile for details'}</b>{#if tip}<span class="num">{size(tip.size)}</span><span class="num muted">{growth(tip.growth)}</span><span class="muted cut grow">{tip.note ?? ''}</span>{:else}<span class="muted">Click opens a folder. {app.info.platform === 'windows' ? 'Ctrl' : '⌘'}-click selects it.</span>{/if}</div>
    {:else}
      <div class="body"><div class="panel">{#each nodes as n (n.path)}
        <div class="row"><Check checked={!!picked[n.path]} label={`Select ${n.name}`} onchange={() => toggle(n)} />
          {#if n.dir}<button class="link cut" onclick={() => go(n.path)}>{n.name}</button>{:else}<span class="cut">{n.name}</span>{/if}
          <span class="muted cut grow">{n.note ?? ''}</span><span class="num muted">{growth(n.growth)}</span><span class="num sz">{size(n.size)}</span>
          <button class="link" onclick={() => call('reveal', { path: n.path }).catch((e) => toast(e, true))}>Show</button></div>{/each}</div></div>
    {/if}
    {#if chosen.length}<div class="foot"><span class="grow"><b class="num">{size(chosen.reduce((a, n) => a + n.size, 0))}</b> <span class="muted">selected, {count(chosen.length, 'item')}</span></span>
      <button onclick={() => (picked = {})}>Clear selection</button><button class="primary" onclick={remove}>Review and remove</button></div>{/if}
  {/if}
</div>

<style>
  .acts { display: flex; gap: 12px; }
  .crumbs { padding: 0 32px 12px; display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  .crumbs button:disabled { opacity: 1; text-decoration: none; font-weight: 600; }
  .mapwrap { flex: 1; min-height: 0; padding: 0 32px; }
  .map { position: relative; height: 100%; }
  .tile, .tile:hover:not(:disabled) { position: absolute; border-radius: 10px; padding: 9px 12px; min-height: 0; background: var(--oat); display: flex; flex-direction: column; align-items: flex-start; overflow: hidden; text-align: left; line-height: 1.35; }
  .tile span { max-width: 100%; }
  .tile .num { font: 14px var(--serif); color: var(--ink); }
  .tile.file { background: var(--card); }
  .tile:hover:not(:disabled), .tile:focus-visible { background: var(--feature); }
  .tile.sel, .tile.sel:hover:not(:disabled), .tile.sel .num { background: var(--ink); color: var(--page); }
  .tile.tiny { padding: 0; border-radius: 5px; }
  .tile:focus-visible { z-index: 1; outline-offset: -2px; }
  .tip { display: flex; gap: 14px; padding: 14px 32px 16px; min-height: 50px; align-items: baseline; }
  .tip .muted { font: 14px var(--serif); }
  .sz { width: 80px; text-align: right; }
</style>
