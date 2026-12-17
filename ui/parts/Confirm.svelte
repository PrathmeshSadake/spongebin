<script>
  import { call, on } from '../lib/api.js'
  import { app, toast } from '../lib/state.svelte.js'
  import { size, count, short } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  const job = app.confirm
  const ids = job.items.map((i) => i.id)
  const bin = app.info.platform === 'windows' ? 'Recycle Bin' : 'Trash'
  let permanent = $state(app.settings.permanent)
  let plan = $state(null)
  let step = $state('review')
  let progress = $state({ done: 0, total: 1, name: '' })
  let report = $state(null)
  let emptied = $state(false)
  let box

  $effect(() => {
    box.showModal()
    call('remove', { ids, permanent: false, dryRun: true }).then((r) => (plan = r)).catch(fail)
    const off = on('removing', (p) => (progress = p))
    return () => off.then((f) => f?.())
  })
  function fail(e) { toast(e, true); job.close([]) }
  function leave() { if (step !== 'working') job.close(report?.cleanedIds ?? []) }

  async function go() {
    step = 'working'
    try {
      report = await call('remove', { ids, permanent, dryRun: false })
      step = 'done'
    } catch (e) { fail(e) }
  }
  async function undo() {
    try {
      const u = await call('undo', { run: report.run })
      toast(u.failed.length ? `Put back ${u.restored}. ${count(u.failed.length, 'item')} couldn't be put back: ${u.failed[0][1]}` : `Put back ${count(u.restored, 'item')}`, u.failed.length > 0)
      job.close([])
      if (job.onundo) job.onundo()
    } catch (e) { toast(e, true) }
  }
  async function empty() {
    try { await call('empty_trash'); emptied = true } catch (e) { toast(e, true) }
  }
</script>

<dialog bind:this={box} oncancel={(e) => { e.preventDefault(); leave() }} aria-labelledby="ct">
  {#if step === 'review'}
    <h1 id="ct">{job.title ?? 'Review what will be removed'}</h1>
    {#if !plan}
      <p class="wait"><span class="spin"></span> Listing the exact files…</p>
    {:else}
      <p class="muted">{count(plan.paths.length, 'path')}, {size(plan.freed)}. Nothing has been removed yet.</p>
      <div class="list">
        {#each plan.paths.slice(0, 400) as p}<div class="path">{short(p, app.info.home)}</div>{/each}
        {#if plan.paths.length > 400}<div class="path">and {plan.paths.length - 400} more</div>{/if}
      </div>
      {#if plan.problems.length}
        <details><summary>{count(plan.problems.length, 'path')} will be kept</summary>
          <div class="list small">{#each plan.problems.slice(0, 100) as p}<div class="path">{short(p.path, app.info.home)}: {p.reason}</div>{/each}</div>
        </details>
      {/if}
      <fieldset>
        <legend class="sr">How to remove</legend>
        <label><input type="radio" name="how" checked={!permanent} onchange={() => (permanent = false)} />
          <span><b>Move to {bin}</b><span class="hint">You can put it back. The space is only freed once you empty the {bin}.</span></span></label>
        <label><input type="radio" name="how" checked={permanent} onchange={() => (permanent = true)} />
          <span><b>Delete permanently</b><span class="hint">Frees the space right away. This can't be undone.</span></span></label>
      </fieldset>
    {/if}
    <div class="acts">
      <button onclick={leave}>{t('Cancel')}</button>
      <button class="primary" disabled={!plan?.paths.length} onclick={go}>{permanent ? t('Delete permanently') : `Move to ${bin}`}</button>
    </div>
  {:else if step === 'working'}
    <h1 id="ct">{permanent ? 'Deleting…' : `Moving to ${bin}…`}</h1>
    <progress max={progress.total} value={progress.done}></progress>
    <p class="muted cut">{progress.name || ' '}</p>
  {:else}
    <h1 id="ct">{report.removed === 0 ? 'Nothing was removed' : report.permanent || emptied ? `Freed ${size(report.freed)}` : `Moved ${size(report.freed)} to the ${bin}`}</h1>
    {#if report.removed && !report.permanent && !emptied}
      <p>Empty the {bin} to free the space. That deletes everything in it, including things you put there earlier.</p>
    {:else if report.removed && !emptied}
      <p class="muted">Files shared with other folders can make the real gain a little smaller.</p>
    {/if}
    {#if report.problems.length}
      <p>{count(report.problems.length, 'path')} stayed where {report.problems.length === 1 ? 'it was' : 'they were'}:</p>
      <div class="list small">{#each report.problems.slice(0, 100) as p}<div class="path">{short(p.path, app.info.home)}: {p.reason}</div>{/each}</div>
    {/if}
    <div class="acts">
      {#if report.removed && !report.permanent && !emptied}
        <button onclick={undo}>{t('Put back')}</button>
        <button onclick={empty}>Empty {bin}</button>
      {/if}
      <button class="strong" onclick={leave}>{t('Done')}</button>
    </div>
  {/if}
</dialog>

<style>
  dialog { border: 0; border-radius: 24px; padding: 32px; width: min(660px, 90vw); background: var(--card); color: var(--ink); }
  dialog::backdrop { background: var(--veil); }
  dialog h1 { font: 400 34px/1.15 var(--serif); letter-spacing: -0.005em; }
  dialog > :global(* + *) { margin-top: 16px; }
  .list { background: var(--page); border-radius: 16px; padding: 14px 18px; max-height: 180px; overflow-y: auto; }
  .small { max-height: 120px; }
  fieldset { border: 0; padding: 0; display: grid; margin-inline: 0; gap: 4px; }
  .sr { position: absolute; clip-path: inset(50%); }
  label { display: flex; gap: 12px; padding: 8px 0; }
  label input { margin-top: 2px; }
  .acts { display: flex; justify-content: flex-end; gap: 10px; align-items: center; margin-top: 24px; }
  .wait { display: flex; gap: 10px; align-items: center; min-height: 80px; }
  progress { width: 100%; accent-color: var(--ink); }
  summary { font: 14px var(--serif); color: var(--ink2); }
</style>
