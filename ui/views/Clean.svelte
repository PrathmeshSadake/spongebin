<script>
  import Head from '../parts/Head.svelte'
  import Orb from '../parts/Orb.svelte'
  import Icon from '../parts/Icon.svelte'
  import Bars from '../parts/Bars.svelte'
  import Check from '../parts/Check.svelte'
  import ItemRow from '../parts/ItemRow.svelte'
  import { call } from '../lib/api.js'
  import { app, scan, toggleNodeModules, confirmRemoval, protect, refresh, toast } from '../lib/state.svelte.js'
  import { size, sum, count } from '../lib/fmt.js'

  let { active } = $props()
  const groups = [
    ['browser', 'Browsers', 'Caches only. Your tabs, passwords and bookmarks stay.'],
    ['app', 'App caches', 'Files apps keep to start faster and make again when needed.'],
    ['developer', 'Developer tools', 'Package caches and build products.'],
    ['ai', 'AI tools', 'Caches from coding assistants. Sessions and models are listed but never selected for you.'],
    ['system', 'System data', 'Logs, system caches, crash reports, snapshots and old macOS installers.'],
    ['installer', 'Installers', 'Disk images and setup files in Downloads and on the Desktop.'],
    ['leftover', 'Leftovers from removed apps', 'Matched by app identifier. Look before you select.'],
    ['privacy', 'Privacy', 'Browser history and cookies. Nothing here is selected for you.'],
    ['personal', 'Kept apart', 'Virtual machines, backups and emulators. Not counted above, and never selected for you.'],
  ]
  let open = $state({})
  const of = (g) => app.items.filter((i) => i.group === g)
  const picked = $derived(app.items.filter((i) => i.selected))
  const total = $derived(sum(picked))
  const found = $derived(app.items.filter((i) => i.group !== 'personal'))
  const nm = $derived(of('node_modules'))
  const nmPicked = $derived(nm.filter((i) => i.selected))
  const mac = $derived(app.info.platform === 'macos')
  const disk = $derived(app.info.diskTotal || 1)
  const used = $derived(disk - app.info.diskFree)
  const take = $derived(Math.min(total, used))
  const figure = $derived(size(app.scanning ? sum(found) : total).split(' '))

  let hour = $state(new Date().getHours())
  $effect(() => { if (active) hour = new Date().getHours() })
  const hello = $derived((hour >= 5 && hour < 12 ? 'Good morning' : hour >= 12 && hour < 17 ? 'Good afternoon' : 'Good evening') + (app.settings.name ? `, ${app.settings.name}` : ''))

  const nmFolders = $derived((app.projects ?? []).filter((i) => i.owner === 'node_modules'))
  const tiles = $derived([
    { view: 'projects', icon: 'folder', title: 'Projects', note: app.projects ? `${size(sum(app.projects))} of build files, ${count(nmFolders.length, 'node_modules folder')}` : 'Looking for build files…' },
    { view: 'large', icon: 'file', title: 'Large files', note: app.large ? `${count(app.large.length, 'file')} over 50 MB, ${size(sum(app.large))}` : 'Looking for files over 50 MB…' },
    { view: 'duplicates', icon: 'copy', title: 'Duplicates', note: app.duplicates ? (app.duplicates.length ? `${count(new Set(app.duplicates.map((i) => i.set)).size, 'file')} with extra copies` : 'None found') : 'Find files you have twice' },
    { view: 'apps', icon: 'apps', title: 'Apps', note: app.apps ? `${app.apps.length} installed, ${size(sum(app.apps))}` : 'Measuring your apps…' },
  ])
  const chart = $derived([['node_modules', 'node_modules'], ...groups].filter(([g]) => g !== 'personal')
    .map(([g, label]) => ({ key: g, label, value: sum(of(g)), part: sum(of(g).filter((i) => i.selected)) }))
    .filter((r) => r.value).toSorted((a, b) => b.value - a.value))

  const go = () => confirmRemoval(picked, { onundo: scan })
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
        <span class="grow"><b>{title}</b><span class="hint">{hint}</span></span>
        <span class="num">{sel.length ? `${size(sum(sel))} of ` : ''}{size(sum(list))}</span>
        <span class="chev" class:down={open[id]}></span>
      </button>
    </div>
    {#if open[id]}<div class="items">{#each list as item (item.id)}<ItemRow {item} onprotect={protect} />{/each}
      {#if id === 'system' && app.snapshots.length}<div class="row"><span class="grow">{count(app.snapshots.length, 'Time Machine snapshot')}<span class="hint">macOS removes these by itself when space runs low.</span></span><button onclick={() => (app.view = 'care')}>Manage</button></div>{/if}</div>{/if}
  </section>
{/snippet}

<div class="view">
  <Head title={hello}>{app.scanning ? 'Looking for files you can clear…' : total ? `You can clear ${size(total)} right now. Nothing is removed until you review the list.` : 'Nothing is removed until you review the list.'}</Head>
  <div class="body">
    <div class="hero">
      <section class="stage">
        <Orb value={figure[0]} unit={figure[1]} note={app.scanning ? 'found so far' : 'selected'} busy={app.scanning} active={active && !app.confirm} />
        <p>{app.scanning ? 'Scanning your disk…' : take ? `${size(app.info.diskFree + take)} free after cleaning` : 'Select something to clear'}</p>
      </section>
      <div class="side">
        <section class="panel card">
          <div class="used"><span class="v">{Math.round((used / disk) * 100)}% <small>used</small></span><span class="muted num">{size(app.info.diskFree)} free of {size(disk)}</span></div>
          <div class="bar" role="img" aria-label={`${size(used)} used, ${size(take)} of it selected, ${size(app.info.diskFree)} free`}><i class="used-bar" style:width="{((used - take) / disk) * 100}%"></i><i class="take" style:width="{(take / disk) * 100}%"></i></div>
        </section>
        <div class="tiles">{#each tiles as x}
          <button class="tile" onclick={() => (app.view = x.view)}><span class="chip"><Icon name={x.icon} /></span><span class="go"><Icon name="next" size={16} /></span><b>{x.title}</b><span class="hint">{x.note}</span></button>{/each}</div>
      </div>
    </div>

    <section class="panel nm">
      <label class="row">
        <Check checked={app.settings.includeNodeModules} disabled={app.scanning || app.nmBusy} label="Delete node_modules in every project" onchange={toggleNodeModules} />
        <span class="grow"><b>Delete node_modules in every project</b>
          <span class="hint">Your code stays. Run install in a project to get its packages back.</span></span>
        {#if app.nmBusy || (app.scanning && app.settings.includeNodeModules && !app.groupsDone.includes('node_modules'))}
          <span class="spin"></span>
        {:else if nm.length}
          <span class="num amount"><b>{size(sum(nmPicked))}</b><span class="hint">in {count(nmPicked.length, 'project')}</span></span>
        {/if}
      </label>
      {#if nm.length}
        <button class="link show" aria-expanded={!!open.nm} onclick={() => (open.nm = !open.nm)}>{open.nm ? 'Hide projects' : 'Choose projects'}</button>
        {#if open.nm}<div class="items">{#each nm as item (item.id)}<ItemRow {item} owner={null} onprotect={protect} />{/each}</div>{/if}
      {/if}
    </section>

    <div class="gap"></div>
    <Bars title="Where the space is" hint="The solid part is selected" rows={chart} loading={app.scanning} />

    {#if mac && !app.info.fullDiskAccess && !app.scanning}
      <div class="notice"><span class="grow">Safari, the Trash and some app data are left out, because macOS hides them until you allow Full Disk Access.</span>
        <button onclick={() => call('open_system', { what: 'access' })}>Open System Settings</button>
        <button onclick={() => call('restart')}>Reopen app</button></div>
    {/if}

    <div class="sect"><h2 class="grow">Everything found</h2></div>
    <div class="panel">{#each groups as [id, title, hint]}
      {@const list = of(id)}
      {#if list.length}{@render group(id, title, hint, list)}
      {:else if app.scanning && !app.groupsDone.includes(id)}
        <section class="group"><div class="row"><span class="spin"></span><span class="grow"><b>{title}</b><span class="hint">{hint}</span></span></div></section>
      {/if}
    {/each}
    {#if !app.scanning && !app.items.length}<div class="row">Nothing to clean right now.</div>{/if}
    </div>

    {#if app.info.trash > 0}
      <section class="panel"><div class="row"><span class="grow"><b>Trash</b><span class="hint">Already deleted by you, still using space.</span></span>
        <span class="num">{size(app.info.trash)}</span><button class:strong={sure} onclick={emptyTrash}>{sure ? 'Delete for good?' : 'Empty Trash'}</button></div></section>
    {/if}
  </div>
  <div class="foot">
    <span class="grow"><b class="num">{size(total)}</b> <span class="muted">selected, {count(picked.length, 'item')}</span></span>
    <button onclick={scan} disabled={app.scanning}>{app.scanning ? 'Scanning…' : 'Scan again'}</button>
    <button class="primary" disabled={!picked.length || app.scanning || app.nmBusy} onclick={go}>Review and clean</button>
  </div>
</div>

<style>
  .hero { display: grid; grid-template-columns: minmax(290px, 5fr) 7fr; gap: 12px; margin-bottom: 12px; }
  /* Dark in both themes, so the dots always read as light. */
  .stage { background: #141413; border-radius: 24px; display: grid; justify-items: center; align-content: center; gap: 2px; padding: 14px 16px 22px; overflow: hidden; }
  :global([data-theme='dark']) .stage { background: #0c0c0b; }
  .stage p { color: #b0aea5; }
  .side { display: grid; gap: 12px; grid-template-rows: auto 1fr; }
  .used { display: flex; justify-content: space-between; align-items: baseline; }
  .used-bar { background: var(--unticked); }
  .tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  .tile { position: relative; background: var(--card); border-radius: 24px; padding: 16px 18px; text-align: left; white-space: normal; display: grid; align-content: start; gap: 2px; font-weight: 400; }
  .tile b { font: 650 15px/1.3 var(--title); margin-top: 8px; }
  .chip { width: 36px; height: 36px; border-radius: 50%; display: grid; place-items: center; background: var(--soft); }
  .go { position: absolute; top: 25px; right: 18px; color: var(--ink2); }
  .open, .open:hover:not(:disabled) { display: flex; align-items: center; gap: 12px; background: none; padding: 0; min-height: 0; text-align: left; border-radius: 6px; font-weight: 400; white-space: normal; }
  .chev { width: 7px; height: 7px; border: solid var(--ink2); border-width: 0 1.5px 1.5px 0; transform: rotate(45deg); transition: transform 0.15s; flex: none; margin: -3px 2px 0 4px; }
  .chev.down { transform: rotate(-135deg); margin-top: 3px; }
  .group:first-child { padding-top: 6px; }
  .group:last-child { padding-bottom: 6px; }
  .items { margin: 0 12px 12px; border-radius: 16px; background: var(--nested); }
  .gap { height: 12px; }
  .nm { background: var(--feature); }
  .nm .items { background: var(--soft); }
  .nm > .row { padding-block: 18px; }
  .nm b { font: 650 17px/1.35 var(--title); }
  .nm .hint { color: var(--ink); }
  .nm .amount { text-align: right; }
  .nm .amount b { display: block; }
  .nm .show { margin: -8px 0 18px 53px; }
</style>
