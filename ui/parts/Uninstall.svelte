<script>
  import Check from './Check.svelte'
  import { call } from '../lib/api.js'
  import { app, loadApps, loadTools, refresh, toast } from '../lib/state.svelte.js'
  import { size, sum, short, count } from '../lib/fmt.js'
  const a = app.uninstall
  const tool = !!a.tool
  const win = app.info.platform === 'windows' && !tool
  // Homebrew, npm and Bun remove the program themselves. Only its data can come back from the Trash.
  const managed = tool && ['brew', 'npm', 'bun'].includes(a.source)
  const reload = () => (tool ? loadTools() : loadApps())
  let parts = $state(null)
  let step = $state('review')
  let report = $state(null)
  let box
  const picked = $derived((parts ?? []).filter((p) => p.selected))
  const warn = $derived(parts?.[0]?.note)
  $effect(() => {
    box.showModal()
    call(tool ? 'tool_parts' : 'app_parts', { id: a.id }).then((p) => (parts = p)).catch((e) => { toast(e, true); close() })
  })
  function close() { if (step !== 'working') app.uninstall = null }
  async function go() {
    step = 'working'
    try {
      if (managed) await call('uninstall_tool', { id: a.id })
      report = !picked.length ? { removed: 0, freed: 0, problems: [] } : await call('remove', { ids: picked.map((p) => p.id), permanent: false, dryRun: false })
      step = 'done'
      reload(); refresh()
    } catch (e) { toast(e, true); step = 'review' }
  }
  async function runWindows() {
    try { await call('run_uninstaller', { id: a.id }); step = 'windows' } catch (e) { toast(e, true) }
  }
  async function undo() {
    try {
      const u = await call('undo', { run: report.run })
      toast(u.failed.length ? `${count(u.failed.length, 'item')} couldn't be put back: ${u.failed[0][1]}` : `${a.name} is back`, u.failed.length > 0)
    } catch (e) { toast(e, true) }
    app.uninstall = null; reload(); refresh()
  }
</script>

<dialog bind:this={box} oncancel={(e) => { e.preventDefault(); close() }} aria-labelledby="ut">
  <div class="who">
    {#if app.icons[a.id]}<img src={app.icons[a.id]} width="64" height="64" alt="" />{:else}<span class="noicon">{a.name[0]}</span>{/if}
    <div class="grow">
      <h1 id="ut">{step === 'done' ? (report.removed || managed ? `${a.name} was uninstalled` : `${a.name} wasn't uninstalled`) : step === 'working' ? `Uninstalling ${a.name}…` : `Uninstall ${a.name}?`}</h1>
      <p class="muted">{step === 'done' ? (report.removed ? `${size(report.freed)} moved to the Trash. Empty it to free the space.` : managed ? 'Its data was kept.' : 'Nothing was removed.') : step === 'working' ? (tool ? 'This can take a moment.' : 'macOS may ask for your password.') : managed ? `${{ brew: 'Homebrew', npm: 'npm', bun: 'Bun' }[a.source]} removes the program. Files you tick below move to the Trash.` : win ? 'This starts the app’s own Windows uninstaller.' : 'The app and the files below move to the Trash, so you can still put them back.'}</p>
    </div>
  </div>
  {#if step === 'review' || step === 'windows'}
    {#if warn}<p class="warn">{warn}</p>{/if}
    {#if !parts}<p class="wait"><span class="spin"></span> Finding its files…</p>
    {:else if parts.length}
      {#if tool}<p>{managed ? 'Also remove' : 'Remove'}:</p>{/if}
      {#if win}<p>{step === 'windows' ? 'When the uninstaller has finished, remove what it left behind:' : 'It may leave these behind:'}</p>{/if}
      <div class="list">{#each parts as p (p.id)}
        <label><Check checked={p.selected} label={`Remove ${p.name}`} onchange={(v) => (p.selected = v)} />
          <span class="grow cut"><b>{p.what.replace(/\.$/, '')}</b><span class="hint cut" title={p.paths[0]}>{short(p.paths[0], app.info.home)}</span></span>
          {#if !p.selected && p.safety === 'review'}<span class="tag">Check first</span>{/if}<span class="num">{size(p.size)}</span></label>{/each}</div>
    {/if}
    <div class="acts"><button onclick={close}>Cancel</button>
      {#if win && step === 'review'}<button class="primary" onclick={runWindows}>Uninstall</button>
      {:else}<button class="primary" disabled={!parts || (!managed && !picked.length)} onclick={go}>{win ? 'Remove leftovers' : 'Uninstall'}{picked.length || managed ? `, ${size(sum(picked) + (managed ? a.size : 0))}` : ''}</button>{/if}</div>
  {:else if step === 'working'}<p class="wait"><span class="spin"></span> {managed ? 'Removing the program…' : 'Moving files to the Trash…'}</p>
  {:else}
    {#if report.problems.length}<div class="list">{#each report.problems as p}<div class="path">{short(p.path, app.info.home)}: {p.reason}</div>{/each}</div>{/if}
    <div class="acts">{#if report.removed}<button onclick={undo}>Put back</button>{/if}<button class="strong" onclick={close}>Done</button></div>
  {/if}
</dialog>

<style>
  dialog { border: 0; border-radius: 24px; padding: 30px; width: min(580px, 90vw); background: var(--card); color: var(--ink); }
  dialog::backdrop { background: var(--veil); }
  dialog > :global(* + *) { margin-top: 18px; }
  h1 { font-size: 22px; }
  .who { display: flex; gap: 18px; align-items: center; }
  .who p { margin-top: 4px; }
  .noicon { width: 64px; height: 64px; border-radius: 16px; background: var(--oat); display: grid; place-items: center; font: 700 26px var(--title); flex: none; }
  .warn { background: var(--feature); border-radius: 14px; padding: 12px 16px; }
  .list { background: var(--page); border-radius: 16px; padding: 8px 18px; max-height: 260px; overflow-y: auto; }
  label { display: flex; gap: 12px; align-items: center; padding: 8px 0; }
  .wait { display: flex; gap: 10px; align-items: center; min-height: 60px; }
  .acts { display: flex; justify-content: flex-end; gap: 10px; }
</style>
