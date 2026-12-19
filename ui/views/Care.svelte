<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bones from '../parts/Bones.svelte'
  import Check from '../parts/Check.svelte'
  import { call, on } from '../lib/api.js'
  import { app, toast, refresh } from '../lib/state.svelte.js'
  import { count } from '../lib/fmt.js'
  let { active } = $props()
  let tasks = $state(null)
  let results = $state({})
  let running = $state(false)
  let snaps = $state([])
  const picked = $derived((tasks ?? []).filter((x) => x.selected && !x.skip))
  const admin = $derived(picked.some((x) => x.admin))
  const groups = [['system', 'System'], ['developer', 'Developer tools']]

  $effect(() => { if (active && !tasks) load() })
  $effect(() => { const off = on('task', (r) => (results[r.id] = r)); return () => off.then((f) => f?.()) })
  async function load() {
    try { [tasks, snaps] = await Promise.all([call('list_tasks'), call('list_snapshots')]) } catch (e) { toast(e, true); tasks = [] }
  }
  async function run() {
    running = true; results = {}
    try { for (const r of await call('run_tasks', { ids: picked.map((x) => x.id) })) results[r.id] = r } catch (e) { toast(e, true) }
    running = false; refresh()
  }
  async function dropSnaps() {
    try { await call('delete_snapshots', { dates: $state.snapshot(snaps) }); toast('Snapshots deleted') } catch (x) { toast(x, true) }
    snaps = await call('list_snapshots'); refresh()
  }
</script>

<div class="view">
  <Head title="Maintenance">One-off fixes. Run them when something misbehaves, not as a routine.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Ready to run" value={tasks ? tasks.filter((x) => !x.skip).length : null} unit={tasks ? `of ${tasks.length}` : ''} />
      <Stat label="Can't run now" value={tasks ? tasks.filter((x) => x.skip).length : null} note="The reason is next to each one" />
      {#if app.info.platform === 'macos'}<Stat label="Local snapshots" value={tasks ? snaps.length : null} note="Kept by Time Machine" />{/if}
    </div>
    {#if !tasks}<Bones />{:else}
      {#each groups as [g, title]}
        <h2>{title}</h2>
        <div class="panel">{#each tasks.filter((x) => x.group === g) as x (x.id)}
          <label class="row" class:off={x.skip}>
            <Check checked={x.selected && !x.skip} disabled={!!x.skip || running} label={x.name} onchange={(v) => (x.selected = v)} />
            <span class="grow">{x.name}<span class="hint">{x.skip ?? x.what}</span></span>
            {#if results[x.id]}<span class="tag">{results[x.id].message}</span>{:else if x.admin}<span class="hint">Needs password</span>{/if}
          </label>{/each}</div>
      {/each}
      {#if app.info.platform === 'macos'}
        <h2>Local snapshots</h2>
        <div class="panel"><div class="row"><span class="grow">{snaps.length ? `${count(snaps.length, 'Time Machine snapshot')} on this disk` : 'No Time Machine snapshots on this disk'}
          <span class="hint">Snapshots hold on to deleted files. macOS removes them by itself when space runs low.</span></span>
          {#if snaps.length}<button onclick={dropSnaps}>Delete all…</button>{/if}</div></div>
      {/if}
    {/if}
  </div>
  {#if tasks}<div class="foot"><span class="grow muted">{count(picked.length, 'task')} selected{admin ? '. Asks for your password once.' : ''}</span>
    <button class="primary" disabled={!picked.length || running} onclick={run}>{running ? 'Running…' : 'Run selected'}</button></div>{/if}
</div>

<style>
  .off { color: var(--ink2); }
</style>
