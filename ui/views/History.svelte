<script>
  import { call } from '../lib/api.js'
  import { app, toast, refresh } from '../lib/state.svelte.js'
  import { size, date, count, short } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  let { active } = $props()
  let runs = $state(null)
  let open = $state({})
  $effect(() => { if (active) load() })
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
  <div class="head"><div class="grow"><h1>{t('History')}</h1><p class="muted">Everything this app has removed. It's kept on this computer only.</p></div></div>
  <div class="body">
    {#if !runs?.length}<div class="empty"><p>{runs ? 'Nothing has been removed yet.' : ''}</p></div>{:else}
      {#each runs as r (r.id)}<section class="panel">
        <div class="row"><span class="grow"><b>{size(r.size)}</b> {r.trash ? 'moved to the ' + (app.info.platform === 'windows' ? 'Recycle Bin' : 'Trash') : 'deleted permanently'}<span class="hint">{date(r.time)}, {count(r.ok, 'path')}</span></span>
          {#if r.back}<span class="tag">Put back</span>{/if}
          <button class="link" aria-expanded={!!open[r.id]} onclick={() => (open[r.id] = !open[r.id])}>{open[r.id] ? 'Hide' : 'Details'}</button>
          {#if r.can}<button onclick={() => undo(r)}>{t('Put back')}</button>{/if}</div>
        {#if open[r.id]}<div class="list">{#each r.list.slice(0, 300) as e}<div class="ln"><span class="path grow">{short(e.path, app.info.home)}{e.error ? `: ${e.error}` : ''}</span><span class="num muted">{size(e.size)}</span></div>{/each}</div>{/if}
      </section>{/each}{/if}
  </div>
</div>

<style>
  .list { margin: 0 12px 12px; border-radius: 16px; background: var(--nested); padding: 12px 16px; }
  .ln { display: flex; gap: 14px; }
</style>
