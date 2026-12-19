<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bars from '../parts/Bars.svelte'
  import Bones from '../parts/Bones.svelte'
  import Check from '../parts/Check.svelte'
  import { call, pickFolder } from '../lib/api.js'
  import { app, loadMap, confirmRemoval, toast } from '../lib/state.svelte.js'
  import { layout } from '../lib/treemap.js'
  import { size, count, short, date } from '../lib/fmt.js'
  let { active } = $props()
  const info = $derived(app.map)
  const busy = $derived(!!app.busy.map)
  let path = $state('')
  let nodes = $state([])
  let mode = $state('map')
  let picked = $state({})
  let w = $state(0), h = $state(0)
  let tip = $state(null)
  let menu = $state(null)
  function openMenu(n, e) {
    e.preventDefault()
    if (n.rest) return
    menu = { node: n, x: Math.min(e.clientX, innerWidth - 220), y: Math.min(e.clientY, innerHeight - 190) }
  }
  $effect(() => { if (active && !app.map) loadMap() })
  // A new scan starts again at the top.
  $effect(() => { if (app.map) { nodes = app.map.nodes; path = app.map.root; picked = {}; tip = null } })
  const top = $derived((info?.nodes ?? []).slice(0, 7).map((n) => ({ key: n.path, label: n.name, value: n.size })))
  const grown = $derived((info?.nodes ?? []).filter((n) => n.growth > 5e6).toSorted((a, b) => b.growth - a.growth))
  const whole = $derived(app.info.platform === 'windows' ? 'C:\\' : '/')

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

  async function go(p) { try { nodes = await call('map_list', { path: p }); path = p; tip = null } catch (e) { toast(e, true) } }
  const toggle = (n) => { if (n.locked) { toast(`${n.name} is view only`); return } if (picked[n.path]) delete picked[n.path]; else picked[n.path] = $state.snapshot(n) }
  async function remove(list = chosen) {
    try {
      const items = await call('map_pick', { nodes: list.map((n) => n.path) })
      const gone = await confirmRemoval(items, { onundo: () => loadMap(info.root) })
      if (gone.size) { picked = {}; go(path) }
    } catch (e) { toast(e, true) }
  }
  function click(n, e) { if (n.rest) mode = 'list'; else if (e.metaKey || e.ctrlKey || !n.dir) toggle(n); else go(n.path) }
  const growth = (g) => (g == null || Math.abs(g) < 5e6 ? '' : `${g > 0 ? '+' : '−'}${size(Math.abs(g))}`)
</script>

<div class="view">
  <Head title="Storage">{info ? `${size(info.total)} in ${short(info.root, app.info.home)}${info.previousTime ? `. Changes are since ${date(info.previousTime)}.` : ''}` : 'Which folders take the most space.'}</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Measured" value={info ? size(info.total) : null} note={busy ? `${count(app.mapFiles, 'file')} so far` : info?.root === app.info.home ? 'In your home folder' : short(info?.root ?? '', app.info.home)} />
      <Stat label="Largest folder" value={info ? size(info.nodes[0]?.size ?? 0) : null} note={info?.nodes[0]?.name ?? ''} />
      <Stat label="Grown most" value={info ? (grown[0] ? `+${size(grown[0].growth)}` : 'No change') : null} note={grown[0]?.name ?? (info?.previousTime ? 'Since the last scan' : 'Scan again later to compare')} />
    </div>
    <div class="sect">
      <div class="crumbs grow">{#each crumbs as c, i}{#if i}<span class="muted">/</span>{/if}<button class="link" disabled={c.path === path} onclick={() => go(c.path)}>{c.name}</button>{/each}</div>
      <button disabled={busy} onclick={async () => { const p = await pickFolder(); if (p) loadMap(p) }}>Choose folder…</button>
      <button disabled={busy} onclick={() => loadMap(info?.root === whole ? null : whole)}>{info?.root === whole ? 'Home folder' : 'Whole disk'}</button>
      <div class="tabs"><button aria-pressed={mode === 'map'} onclick={() => (mode = 'map')}>Map</button><button aria-pressed={mode === 'list'} onclick={() => (mode = 'list')}>List</button></div>
    </div>
    {#if !info}<Bones rows={7} text={`${count(app.mapFiles, 'file')} measured`} />
    {:else if mode === 'map'}
      <div class="map" class:busy bind:clientWidth={w} bind:clientHeight={h} role="group" aria-label="Folders by size">
        {#each tiles as b (b.node.path)}
          <button class="tile" class:file={!b.node.dir} class:sel={picked[b.node.path]} class:tiny={!(b.w > 62 && b.h > 50)} style:left="{b.x}px" style:top="{b.y}px" style:width="{Math.max(1, b.w - 4)}px" style:height="{Math.max(1, b.h - 4)}px"
            aria-label={`${b.node.name}, ${size(b.node.size)}`} onclick={(e) => click(b.node, e)} oncontextmenu={(e) => openMenu(b.node, e)} onmouseenter={() => (tip = b.node)} onfocus={() => (tip = b.node)}>
            {#if b.w > 62 && b.h > 50}<span class="cut">{b.node.name}</span><span class="num">{size(b.node.size)}</span>{/if}
          </button>
        {/each}</div>
      <div class="tip"><b class="cut">{tip?.name ?? 'Point at a tile for details'}</b>{#if tip}<span class="num">{size(tip.size)}</span><span class="num muted">{growth(tip.growth)}</span><span class="muted cut grow">{tip.note ?? (tip.locked ? 'View only. This app won’t remove it.' : '')}</span>{:else}<span class="muted">Click opens a folder. {app.info.platform === 'windows' ? 'Ctrl' : '⌘'}-click selects it, and right-click shows more.</span>{/if}</div>
      <Bars title="Largest folders" rows={top} />
    {:else}
      <div class="panel">{#each nodes as n (n.path)}
        <div class="row" role="listitem" oncontextmenu={(e) => openMenu(n, e)}><Check checked={!!picked[n.path]} disabled={n.locked} label={`Select ${n.name}`} onchange={() => toggle(n)} />
          {#if n.dir}<button class="link cut" onclick={() => go(n.path)}>{n.name}</button>{:else}<span class="cut">{n.name}</span>{/if}
          <span class="muted cut grow">{n.note ?? (n.locked ? 'View only' : '')}</span><span class="num muted">{growth(n.growth)}</span><span class="num sz">{size(n.size)}</span>
          <button class="link" onclick={() => call('reveal', { path: n.path }).catch((e) => toast(e, true))}>Show</button></div>{/each}</div>
    {/if}
  </div>
  {#if chosen.length}<div class="foot"><span class="grow"><b class="num">{size(chosen.reduce((a, n) => a + n.size, 0))}</b> <span class="muted">selected, {count(chosen.length, 'item')}</span></span>
    <button onclick={() => (picked = {})}>Clear selection</button><button class="primary" onclick={() => remove()}>Review and remove</button></div>{/if}
</div>

<svelte:window onclick={() => (menu = null)} onblur={() => (menu = null)} onkeydown={(e) => { if (e.key === 'Escape') menu = null }} />
{#if menu}
  {@const n = menu.node}
  <div class="menu" role="menu" style:left="{menu.x}px" style:top="{menu.y}px">
    {#if n.dir}<button role="menuitem" onclick={() => go(n.path)}>Open</button>{/if}
    <button role="menuitem" onclick={() => call('reveal', { path: n.path }).catch((e) => toast(e, true))}>{app.info.platform === 'windows' ? 'Show in Explorer' : 'Show in Finder'}</button>
    <button role="menuitem" disabled={n.locked} onclick={() => toggle(n)}>{picked[n.path] ? 'Deselect' : 'Select'}</button>
    <button role="menuitem" disabled={n.locked} onclick={() => remove([n])}>{n.locked ? 'View only' : 'Remove…'}</button>
  </div>
{/if}

<style>
  .menu { position: fixed; z-index: 9; background: var(--ink); color: var(--page); border-radius: 14px; padding: 6px; width: 200px; display: grid; }
  .menu button { background: none; color: inherit; text-align: left; padding: 8px 12px; border-radius: 9px; font-weight: 450; }
  .menu button:hover:not(:disabled) { background: color-mix(in srgb, var(--page) 16%, transparent); }
  .crumbs { display: flex; gap: 8px; align-items: center; flex-wrap: wrap; }
  .crumbs button:disabled { opacity: 1; text-decoration: none; font-weight: 600; }
  .map { position: relative; height: 370px; transition: opacity 0.2s; }
  .map.busy { opacity: 0.5; pointer-events: none; }
  .tile, .tile:hover:not(:disabled) { position: absolute; border-radius: 10px; padding: 9px 12px; min-height: 0; background: var(--oat); display: flex; flex-direction: column; align-items: flex-start; overflow: hidden; text-align: left; line-height: 1.35; }
  .tile span { max-width: 100%; }
  .tile .num { font-size: 13px; color: var(--ink); }
  .tile.file { background: var(--card); }
  .tile:hover:not(:disabled), .tile:focus-visible { background: var(--feature); }
  .tile.sel, .tile.sel:hover:not(:disabled), .tile.sel .num { background: var(--ink); color: var(--page); }
  .tile.tiny { padding: 0; border-radius: 5px; }
  .tile:focus-visible { z-index: 1; outline-offset: -2px; }
  .tip { display: flex; gap: 14px; padding: 10px 4px 16px; min-height: 48px; align-items: baseline; }
  .sz { width: 80px; text-align: right; }
</style>
