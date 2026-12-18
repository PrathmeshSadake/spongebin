<script>
  import Check from '../parts/Check.svelte'
  import { call, on } from '../lib/api.js'
  import { app, toast, refresh } from '../lib/state.svelte.js'
  import { count } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  let { active } = $props()
  let tab = $state('tasks')
  let tasks = $state(null)
  let results = $state({})
  let running = $state(false)
  let entries = $state(null)
  let snaps = $state([])
  const picked = $derived((tasks ?? []).filter((x) => x.selected && !x.skip))
  const admin = $derived(picked.some((x) => x.admin))
  const groups = [['system', 'System'], ['developer', 'Developer tools']]
  const scopes = { user: 'Only you', all: 'Every user', system: 'Background service' }

  $effect(() => { if (active && !tasks) load() })
  $effect(() => { const off = on('task', (r) => (results[r.id] = r)); return () => off.then((f) => f?.()) })
  async function load() {
    try { [tasks, entries, snaps] = await Promise.all([call('list_tasks'), call('list_startup'), call('list_snapshots')]) } catch (e) { toast(e, true); tasks = [] }
  }
  async function run() {
    running = true; results = {}
    try { for (const r of await call('run_tasks', { ids: picked.map((x) => x.id) })) results[r.id] = r } catch (e) { toast(e, true) }
    running = false; refresh()
  }
  async function flip(e, on) {
    try { await call('set_startup', { id: e.id, on }); if (e.scope === 'system') toast('Takes effect after a restart') } catch (x) { toast(x, true) }
    entries = await call('list_startup')
  }
  async function removeEntry(e) {
    try { await call('remove_startup', { id: e.id }); toast(`${e.label} moved to the Trash. You can put it back from History.`) } catch (x) { toast(x, true) }
    entries = await call('list_startup')
  }
  async function dropSnaps() {
    try { await call('delete_snapshots', { dates: $state.snapshot(snaps) }); toast('Snapshots deleted') } catch (x) { toast(x, true) }
    snaps = await call('list_snapshots'); refresh()
  }
</script>

<div class="view">
  <div class="head"><div class="grow"><h1>{t('Care')}</h1><p class="muted">{tab === 'tasks' ? 'One-off fixes. Run them when something misbehaves, not as a routine.' : 'Programs that start on their own.'}</p></div>
    <div class="tabs"><button aria-pressed={tab === 'tasks'} onclick={() => (tab = 'tasks')}>Maintenance</button><button aria-pressed={tab === 'startup'} onclick={() => (tab = 'startup')}>Startup</button></div></div>
  <div class="body">
    {#if !tasks}<div class="empty"><span class="spin"></span></div>
    {:else if tab === 'tasks'}
      {#each groups as [g, title]}
        <h2>{t(title)}</h2>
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
    {:else}
      <div class="panel">{#each entries as e (e.id)}
        <div class="row"><Check checked={e.enabled} label={`${e.label} starts automatically`} onchange={(v) => flip(e, v)} />
          <span class="grow"><span>{e.label}</span> {#if e.broken}<span class="tag">Its program is gone</span>{/if}<span class="path cut" title={e.program}>{e.program}</span></span>
          <span class="hint">{scopes[e.scope]}</span>{#if e.removable}<button onclick={() => removeEntry(e)}>{t('Remove')}</button>{/if}</div>
      {:else}<div class="empty"><p>Nothing starts on its own.</p></div>{/each}</div>
      <p class="more"><button class="link" onclick={() => call('open_system', { what: 'login' })}>Open login items in {app.info.platform === 'windows' ? 'Windows' : 'System'} Settings</button></p>
    {/if}
  </div>
  {#if tab === 'tasks' && tasks}<div class="foot"><span class="grow muted">{count(picked.length, 'task')} selected{admin ? '. Asks for your password once.' : ''}</span>
    <button class="primary" disabled={!picked.length || running} onclick={run}>{running ? 'Running…' : t('Run selected')}</button></div>{/if}
</div>

<style>
  .off { color: var(--ink2); }
  .path { display: block; max-width: 58ch; }
  .more { margin-top: 16px; }
</style>
