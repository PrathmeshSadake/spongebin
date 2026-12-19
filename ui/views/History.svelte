<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Columns from '../parts/Columns.svelte'
  import { call } from '../lib/api.js'
  import { app, toast, refresh } from '../lib/state.svelte.js'
  import { size, date, count, short, ago } from '../lib/fmt.js'
  let { active } = $props()
  let runs = $state(null)
  let open = $state({})
  $effect(() => { if (active) load() })
  const kept = $derived((runs ?? []).filter((r) => !r.back))
  const months = $derived(Array.from({ length: 6 }, (_, n) => {
    const d = new Date(); d.setDate(1); d.setMonth(d.getMonth() - 5 + n)
    const same = (t) => { const x = new Date(t * 1000); return x.getMonth() === d.getMonth() && x.getFullYear() === d.getFullYear() }
    return { label: d.toLocaleString(undefined, { month: 'short' }), value: kept.filter((r) => same(r.time)).reduce((a, r) => a + r.size, 0) }
  }))
  async function load() {
    const m = new Map()
    for (const e of await call('get_history')) m.set(e.run, [...(m.get(e.run) ?? []), e])
    runs = [...m.entries()].map(([id, list]) => {
      const ok = list.filter((e) => !e.error)
      return { id, list, time: list[0].time, ok: ok.length, size: ok.reduce((a, e) => a + e.size, 0), trash: list[0].action === 'trash', can: ok.some((e) => e.action === 'trash' && !e.restored), back: ok.length > 0 && ok.every((e) => e.restored) }
    })
  }
  async function undo(r) {
    try {
      const u = await call('undo', { run: r.id })
      toast(u.failed.length ? `Put back ${u.restored}. ${count(u.failed.length, 'item')} couldn't be put back: ${u.failed[0][1]}` : `Put back ${count(u.restored, 'item')}`, u.failed.length > 0)
    } catch (e) { toast(e, true) }
    load(); refresh()
  }
</script>

<div class="view">
  <Head title="History">Everything this app has removed. The list stays on this computer.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Cleared in total" value={runs ? size(kept.reduce((a, r) => a + r.size, 0)) : null} note={count(kept.length, 'cleanup')} />
      <Stat label="Can be put back" value={runs ? size((runs ?? []).filter((r) => r.can).reduce((a, r) => a + r.size, 0)) : null} note="Still in the Trash, unless you emptied it" />
      <Stat label="Last cleanup" value={runs ? (runs[0] ? ago(runs[0].time).replace(/^./, (c) => c.toUpperCase()) : 'None yet') : null} note={runs?.[0] ? size(runs[0].size) : 'It will show up here'} />
    </div>
    <Columns title="Cleared by month" rows={months} />
    <div class="sect"><h2>All cleanups</h2></div>
    {#if !runs?.length}<div class="panel"><div class="row"><span class="grow">Nothing has been removed yet<span class="hint">After your first cleanup you can check what went, and put back anything that was moved to the Trash.</span></span><button onclick={() => (app.view = 'clean')}>Go to Clean up</button></div></div>{:else}
      {#each runs as r (r.id)}<section class="panel">
        <div class="row"><span class="grow"><b>{size(r.size)}</b> {r.trash ? 'moved to the ' + (app.info.platform === 'windows' ? 'Recycle Bin' : 'Trash') : 'deleted permanently'}<span class="hint">{date(r.time)}, {count(r.ok, 'path')}</span></span>
          {#if r.back}<span class="tag">Put back</span>{/if}
          <button class="link" aria-expanded={!!open[r.id]} onclick={() => (open[r.id] = !open[r.id])}>{open[r.id] ? 'Hide' : 'Details'}</button>
          {#if r.can}<button onclick={() => undo(r)}>Put back</button>{/if}</div>
        {#if open[r.id]}<div class="list">{#each r.list.slice(0, 300) as e}<div class="ln"><span class="path grow">{short(e.path, app.info.home)}{e.error ? `: ${e.error}` : ''}</span><span class="num muted">{size(e.size)}</span></div>{/each}</div>{/if}
      </section>{/each}{/if}
  </div>
</div>

<style>
  .list { margin: 0 12px 12px; border-radius: 16px; background: var(--nested); padding: 12px 16px; }
  .ln { display: flex; gap: 14px; }
</style>
