<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bars from '../parts/Bars.svelte'
  import Columns from '../parts/Columns.svelte'
  import Bones from '../parts/Bones.svelte'
  import Check from '../parts/Check.svelte'
  import Icon from '../parts/Icon.svelte'
  import { call } from '../lib/api.js'
  import { app, loadProjects, confirmRemoval, saveSettings, forget, toast } from '../lib/state.svelte.js'
  import { size, sum, count, byAge, ago, short } from '../lib/fmt.js'
  let { active } = $props()
  let show = $state('all')
  let find = $state('')
  $effect(() => { if (active && !app.projects) loadProjects() })
  const items = $derived(app.projects ?? [])
  const wait = $derived(!app.projects)
  const fresh = (p) => p.modified && Date.now() / 1000 - p.modified < 7 * 86400

  // One card per project: the folder that holds node_modules, target and so on.
  const projects = $derived.by(() => {
    const m = new Map()
    for (const i of items) {
      const root = i.paths[0].replace(/[\\/][^\\/]+$/, '')
      if (!m.has(root)) m.set(root, { root, name: root.split(/[\\/]/).pop(), items: [], modified: i.modified })
      m.get(root).items.push(i)
    }
    return [...m.values()].map((p) => ({ ...p, size: sum(p.items), nm: p.items.some((i) => i.owner === 'node_modules') })).toSorted((a, b) => b.size - a.size)
  })
  const filters = $derived([['all', 'All', projects.length], ['nm', 'With node_modules', projects.filter((p) => p.nm).length], ['fresh', 'This week', projects.filter(fresh).length], ['idle', 'Not touched lately', projects.filter((p) => !fresh(p)).length]])
  const shown = $derived(projects.filter((p) => (show === 'all' || (show === 'nm' ? p.nm : show === 'fresh' ? fresh(p) : !fresh(p))) && p.root.toLowerCase().includes(find.toLowerCase())))
  const picked = $derived(items.filter((i) => i.selected))
  const nm = $derived(items.filter((i) => i.owner === 'node_modules'))
  const types = $derived([...new Set(items.map((i) => i.owner))].map((k) => ({ label: k, value: sum(items.filter((i) => i.owner === k)) })).toSorted((a, b) => b.value - a.value).slice(0, 6))
  const pick = (p, v) => p.items.forEach((i) => (i.selected = v && i.safety === 'safe'))
  async function keep(p) {
    if (await saveSettings({ protected: [...app.settings.protected, p.root] })) {
      const gone = new Set([...items, ...app.items].filter((i) => i.paths[0].startsWith(p.root)).map((i) => i.id))
      forget(gone)
      toast(`${p.name} is protected. Change this in Settings.`)
    }
  }
</script>

<div class="view">
  <Head title="Projects">Pick a project, or single folders in it. Your code is never touched.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Build files" value={wait ? null : size(sum(items))} note={wait ? 'Looking through your projects…' : `in ${count(projects.length, 'project')}`} />
      <Stat label="node_modules" value={wait ? null : size(sum(nm))} note={wait ? '' : count(nm.length, 'folder')} />
      <Stat label="Largest" value={wait ? null : size(projects[0]?.size ?? 0)} note={projects[0]?.name ?? ''} />
    </div>
    <div class="grid two">
      <Bars title="By type" rows={types} loading={wait} />
      <Columns title="Last worked on" rows={byAge(items)} />
    </div>
    <div class="sect"><div class="tabs grow">{#each filters as [id, label, n]}<button aria-pressed={show === id} onclick={() => (show = id)}>{label} <span class="muted num">{n}</span></button>{/each}</div>
      <input type="search" placeholder="Find a project" aria-label="Find a project" bind:value={find} /></div>
    {#if wait}<Bones text="Looking through your projects…" />
    {:else}<div class="cards">
      {#each shown as p (p.root)}
        {@const sel = p.items.filter((i) => i.selected)}
        {@const can = p.items.filter((i) => i.safety === 'safe')}
        <article class:on={sel.length}>
          <div class="top">
            <span class="face" aria-hidden="true">{p.name.replace(/[^\p{L}\p{N}]/gu, '').slice(0, 2).toUpperCase() || '–'}</span>
            <div class="grow"><h3 class="cut" title={p.name}>{p.name}</h3><div class="hint cut" title={p.root}>{short(p.root, app.info.home)}</div></div>
            <Check checked={can.length > 0 && can.every((i) => i.selected)} some={sel.length > 0} disabled={!can.length} label={`Select ${p.name}`} onchange={(v) => pick(p, v)} />
          </div>
          <div class="flags">
            <span class="flag" class:yes={fresh(p)}><Icon name="clock" size={14} />{fresh(p) ? 'Worked on this week' : p.modified ? `Last worked on ${ago(p.modified)}` : 'No recent activity'}</span>
            {#if !p.nm}<span class="flag">No node_modules</span>{/if}
          </div>
          <div class="folders">{#each p.items as i (i.id)}
            <button class="folder" aria-pressed={i.selected} title={i.rebuild} onclick={() => (i.selected = !i.selected)}>{#if i.selected}<Icon name="tick" size={14} />{/if}{i.owner}<span class="num">{size(i.size)}</span></button>{/each}</div>
          {#each p.items.filter((i) => i.safety !== 'safe') as i}<p class="muted">{i.owner}: {i.note}</p>{/each}
          <div class="end"><b class="num grow">{size(p.size)}</b>
            <button class="ico" title="Show folder" aria-label={`Show ${p.name} in the file manager`} onclick={() => call('reveal', { path: p.root }).catch((e) => toast(e, true))}><Icon name="eye" /></button>
            <button class="ico" title="Always keep this project" aria-label={`Always keep ${p.name}`} onclick={() => keep(p)}><Icon name="shield" /></button></div>
        </article>
      {:else}<div class="panel"><div class="row">{projects.length ? 'No project matches.' : 'No build folders found. Choose where to look in Settings, under Project folders.'}</div></div>{/each}</div>{/if}
  </div>
  <div class="foot"><span class="grow"><b class="num">{size(sum(picked))}</b> <span class="muted">selected, {count(picked.length, 'folder')}</span></span>
    <button onclick={loadProjects} disabled={app.busy.projects}>{app.busy.projects ? 'Scanning…' : 'Scan again'}</button>
    <button class="primary" disabled={!picked.length || app.busy.projects} onclick={() => confirmRemoval(picked, { onundo: loadProjects })}>Review and clean</button></div>
</div>

<style>
  article { background: var(--card); border-radius: 24px; padding: 20px; display: flex; flex-direction: column; gap: 12px; min-width: 0; }
  .top { display: flex; gap: 14px; align-items: center; }
  .face { width: 44px; height: 44px; border-radius: 14px; background: var(--oat); display: grid; place-items: center; font: 700 15px var(--title); flex: none; transition: background 0.2s, color 0.2s; }
  .on .face { background: var(--ink); color: var(--page); }
  h3 { font: 650 16px/1.35 var(--title); letter-spacing: -0.01em; }
  .flags, .folders { display: flex; flex-wrap: wrap; gap: 6px 8px; }
  .flag { display: inline-flex; gap: 5px; align-items: center; font-size: 12px; color: var(--ink2); background: var(--soft); border-radius: 9px; padding: 4px 9px; }
  .flag.yes { background: var(--feature); color: var(--ink); }
  .folder { display: inline-flex; gap: 6px; align-items: center; font-size: 12px; min-height: 30px; padding: 5px 11px; border-radius: 10px; }
  .folder[aria-pressed='true'], .folder[aria-pressed='true']:hover:not(:disabled) { background: var(--ink); color: var(--page); }
  .end { display: flex; align-items: center; gap: 6px; margin-top: auto; }
  .end b { font: 650 20px var(--title); letter-spacing: -0.02em; }
  .ico { padding: 8px; min-height: 0; border-radius: 50%; }
  article p { font-size: 12px; }
</style>
