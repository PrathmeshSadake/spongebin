<script>
  import Capacity from '../parts/Capacity.svelte'
  import Check from '../parts/Check.svelte'
  import ItemRow from '../parts/ItemRow.svelte'
  import { call } from '../lib/api.js'
  import { app, scan, toggleNodeModules, confirmRemoval, protect, refresh, toast } from '../lib/state.svelte.js'
  import { size, sum, count } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'

  const groups = [
    ['browser', 'Browsers', 'Caches only. Your tabs, passwords and bookmarks stay.'],
    ['app', 'App caches', 'Files apps keep to start faster and make again when needed.'],
    ['developer', 'Developer tools', 'Package caches and build products.'],
    ['ai', 'AI tools', 'Caches from coding assistants. Sessions and models are listed but never selected for you.'],
    ['system', 'System', 'Logs, temporary files and old installers.'],
    ['installer', 'Installers', 'Disk images and setup files in Downloads and on the Desktop.'],
    ['leftover', 'Leftovers from removed apps', 'Matched by app identifier. Look before you select.'],
    ['privacy', 'Privacy', 'Browser history and cookies. Nothing here is selected for you.'],
    ['personal', 'Kept apart', 'Virtual machines, backups and emulators. Not counted above, and never selected for you.'],
  ]
  let open = $state({})
  const of = (g) => app.items.filter((i) => i.group === g)
  const picked = $derived(app.items.filter((i) => i.selected))
  const total = $derived(sum(picked))
  const nm = $derived(of('node_modules'))
  const nmPicked = $derived(nm.filter((i) => i.selected))
  const mac = $derived(app.info.platform === 'macos')

  async function go() {
    const gone = await confirmRemoval(picked, { onundo: scan })
    app.items = app.items.filter((i) => !gone.has(i.id))
  }
  async function keep(item) {
    if (await protect(item)) app.items = app.items.filter((i) => i.id !== item.id)
  }
  let sure = $state(false)
  async function emptyTrash() {
    if (!sure) { sure = true; setTimeout(() => (sure = false), 5000); return }
    sure = false
    try { toast(`Freed ${size(await call('empty_trash'))}`) } catch (e) { toast(e, true) }
    refresh()
  }
</script>

{#snippet group(id, title, hint, list)}
  {@const sel = list.filter((i) => i.selected)}
  {@const can = list.filter((i) => i.safety !== 'risky')}
  <section class="group">
    <div class="row">
      <Check checked={can.length > 0 && can.every((i) => i.selected)} some={sel.length > 0} label={`Select all in ${title}`} disabled={!can.length} onchange={(v) => (v ? can : list).forEach((i) => (i.selected = v))} />
      <button class="open grow" aria-expanded={!!open[id]} onclick={() => (open[id] = !open[id])}>
        <span class="grow"><b>{t(title)}</b><span class="hint">{hint}</span></span>
        <span class="num">{sel.length ? `${size(sum(sel))} of ` : ''}{size(sum(list))}</span>
        <span class="chev" class:down={open[id]}></span>
      </button>
    </div>
    {#if open[id]}<div class="items">{#each list as item (item.id)}<ItemRow {item} onprotect={keep} />{/each}</div>{/if}
  </section>
{/snippet}

<div class="view">
  <div class="top"><Capacity gain={total} /></div>
  <div class="body">
    {#if mac && !app.info.fullDiskAccess && app.scanned}
      <div class="notice"><span class="grow serif">Safari, the Trash and some app data are left out, because macOS hides them until you allow Full Disk Access.</span>
        <button onclick={() => call('open_system', { what: 'access' })}>Open System Settings</button>
        <button onclick={() => call('restart')}>Reopen app</button></div>
    {/if}

    <section class="panel nm">
      <label class="row">
        <Check checked={app.settings.includeNodeModules} disabled={app.scanning || app.nmBusy} label={t('Delete node_modules in every project')} onchange={toggleNodeModules} />
        <span class="grow"><b>{t('Delete node_modules in every project')}</b>
          <span class="hint">Your code stays. Run install in a project to get its packages back.</span></span>
        {#if app.nmBusy || (app.scanning && app.settings.includeNodeModules && !app.groupsDone.includes('node_modules'))}
          <span class="spin"></span>
        {:else if nm.length}
          <span class="num amount"><b>{size(sum(nmPicked))}</b><span class="hint">in {count(nmPicked.length, 'project')}</span></span>
        {/if}
      </label>
      {#if nm.length}
        <button class="link show" aria-expanded={!!open.nm} onclick={() => (open.nm = !open.nm)}>{open.nm ? 'Hide projects' : 'Choose projects'}</button>
        {#if open.nm}<div class="items">{#each nm as item (item.id)}<ItemRow {item} owner={null} onprotect={keep} />{/each}</div>{/if}
      {/if}
    </section>

    {#if !app.scanned && !app.scanning}
      <div class="empty">
        <p>Scanning only looks. You'll see every item, and choose what goes, before anything is removed.</p>
        <button class="primary big" onclick={scan}>{t('Scan')}</button>
      </div>
    {:else}
      <div class="panel">{#each groups as [id, title, hint]}
        {@const list = of(id)}
        {#if list.length}{@render group(id, title, hint, list)}
        {:else if app.scanning && !app.groupsDone.includes(id)}
          <section class="group"><div class="row"><span class="spin"></span><span class="muted">{t(title)}</span></div></section>
        {/if}
      {/each}</div>
      {#if app.scanned && !app.scanning && !app.items.length}<div class="empty"><p>Nothing to clean right now.</p></div>{/if}
    {/if}

    {#if app.info.trash > 0}
      <section class="panel"><div class="row"><span class="grow"><b>Trash</b><span class="hint">Already deleted by you, still using space.</span></span>
        <span class="num">{size(app.info.trash)}</span><button class:strong={sure} onclick={emptyTrash}>{sure ? 'Delete for good?' : t('Empty Trash')}</button></div></section>
    {/if}
  </div>
  {#if app.scanned || app.scanning}
    <div class="foot">
      <span class="grow"><b class="num">{size(total)}</b> <span class="muted">selected, {count(picked.length, 'item')}</span></span>
      <button onclick={scan} disabled={app.scanning}>{app.scanning ? t('Scanning…') : t('Scan again')}</button>
      <button class="primary" disabled={!picked.length || app.scanning || app.nmBusy} onclick={go}>{t('Review and clean')}</button>
    </div>
  {/if}
</div>

<style>
  .top { padding: 34px 32px 22px; }
  .open, .open:hover:not(:disabled) { display: flex; align-items: center; gap: 12px; background: none; padding: 0; min-height: 0; text-align: left; border-radius: 6px; font-weight: 400; white-space: normal; }
  .chev { width: 7px; height: 7px; border: solid var(--ink2); border-width: 0 1.5px 1.5px 0; transform: rotate(45deg); transition: transform 0.15s; flex: none; margin: -3px 2px 0 4px; }
  .chev.down { transform: rotate(-135deg); margin-top: 3px; }
  .group:first-child { padding-top: 6px; }
  .group:last-child { padding-bottom: 6px; }
  .items { margin: 0 12px 12px; border-radius: 16px; background: var(--nested); }
  .nm { background: var(--feature); }
  .nm .items { background: var(--soft); }
  .nm > .row { padding-block: 20px; }
  .nm b { font: 600 20px/1.3 var(--sans); }
  .nm .hint { color: var(--ink); font-size: 16px; }
  .nm .amount { text-align: right; }
  .nm .amount b { display: block; }
  .nm .show { margin: -10px 0 20px 52px; }
</style>
