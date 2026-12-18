<script>
  import ItemRow from '../parts/ItemRow.svelte'
  import { call } from '../lib/api.js'
  import { app, confirmRemoval, toast } from '../lib/state.svelte.js'
  import { size, sum, ago } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  let { active } = $props()
  let tab = $state('installed')
  let list = $state(null)
  let find = $state('')
  let sort = $state('size')
  let sel = $state(null)
  let parts = $state(null)
  let icons = $state({})
  let updates = $state(null)
  let checking = $state(false)
  let installing = $state({})
  const win = $derived(app.info.platform === 'windows')
  const shown = $derived((list ?? []).filter((a) => a.name.toLowerCase().includes(find.toLowerCase()))
    .toSorted((a, b) => sort === 'name' ? a.name.localeCompare(b.name) : sort === 'used' ? (a.lastUsed ?? Infinity) - (b.lastUsed ?? Infinity) || b.size - a.size : b.size - a.size))
  const sources = { brew: 'Homebrew', cask: 'Homebrew app', appstore: 'App Store', sparkle: 'Updates itself', winget: 'winget' }

  $effect(() => { if (active && !list) load() })
  async function load() {
    try {
      list = await call('list_apps')
      for (const a of list) icons[a.id] = await call('app_icon', { id: a.id })
    } catch (e) { toast(e, true) }
  }
  async function pick(a) {
    if (sel?.id === a.id) { sel = null; return }
    sel = a; parts = null
    try { const p = await call('app_parts', { id: a.id }); if (sel?.id === a.id) parts = p } catch (e) { toast(e, true) }
  }
  async function remove() {
    const gone = await confirmRemoval(parts.filter((p) => p.selected), { title: `Uninstall ${sel.name}`, onundo: load })
    if (gone.size) { sel = null; load() }
  }
  async function check() {
    checking = true
    try { updates = await call('check_updates') } catch (e) { toast(e, true) }
    checking = false
  }
  async function install(u) {
    installing[u.id] = true
    try { await call('install_update', { id: u.id, source: u.source }); if (u.direct) { updates = updates.filter((x) => x !== u); toast(`${u.name} is up to date`) } } catch (e) { toast(e, true) }
    installing[u.id] = false
  }
</script>

<div class="view">
  <div class="head"><h1 class="grow">{t('Apps')}</h1>
    {#if tab === 'installed'}
      <input type="search" placeholder="Find an app" aria-label="Find an app" bind:value={find} />
      <select bind:value={sort} aria-label="Sort by"><option value="size">Largest first</option>{#if !win}<option value="used">Longest unused first</option>{/if}<option value="name">By name</option></select>
    {/if}
    <div class="tabs"><button aria-pressed={tab === 'installed'} onclick={() => (tab = 'installed')}>Installed</button><button aria-pressed={tab === 'updates'} onclick={() => (tab = 'updates')}>Updates</button></div></div>
  <div class="body">
    {#if tab === 'installed'}
      {#if !list}<div class="empty"><span class="spin"></span><p>Measuring your apps…</p></div>
      {:else if !shown.length}<div class="empty"><p>No app matches “{find}”.</p></div>
      {:else}<div class="panel">
        {#each shown as a (a.id)}
          <div class="app">
            <button class="row line" aria-expanded={sel?.id === a.id} onclick={() => pick(a)}>
              {#if icons[a.id]}<img src={icons[a.id]} width="30" height="30" alt="" />{:else}<span class="noicon">{a.name[0]}</span>{/if}
              <span class="grow"><b>{a.name}</b> <span class="muted">{a.version}</span><span class="hint">{win ? a.publisher : a.lastUsed ? `Opened ${ago(a.lastUsed)}` : 'macOS has no last-opened date'}</span></span>
              <span class="num">{a.size ? size(a.size) : '–'}</span>
            </button>
            {#if sel?.id === a.id}
              <div class="parts">
                {#if !parts}<div class="row"><span class="spin"></span><span class="muted">Finding its files…</span></div>
                {:else}
                  {#each parts as item (item.id)}<ItemRow {item} />{/each}
                  <div class="row end">
                    {#if win}<span class="muted grow">Run the uninstaller first, then remove what it left behind.</span><button onclick={() => call('run_uninstaller', { id: a.id }).catch((e) => toast(e, true))}>Run uninstaller</button>{/if}
                    {#if !win || parts.length}<button class="primary" disabled={!parts.some((p) => p.selected)} onclick={remove}>{win ? 'Remove leftovers' : t('Uninstall')} ({size(sum(parts.filter((p) => p.selected)))})</button>{/if}
                  </div>
                {/if}
              </div>
            {/if}
          </div>
        {/each}</div>{/if}
    {:else if checking}<div class="empty"><span class="spin"></span><p>Checking {win ? 'winget' : 'Homebrew, the App Store and app update feeds'}…</p></div>
    {:else if !updates}<div class="empty"><p>{win ? 'Asks winget which apps have a newer version.' : 'Asks Homebrew, the App Store and each app’s own update feed for newer versions.'} This is the only screen that goes online.</p><button class="primary big" onclick={check}>{t('Check for updates')}</button></div>
    {:else if !updates.length}<div class="empty"><p>Every app that can be checked is up to date.</p><button onclick={check}>Check again</button></div>
    {:else}<div class="panel">{#each updates as u (u.source + u.id)}
      <div class="row"><span class="grow"><b>{u.name}</b> <span class="tag">{sources[u.source]}</span><span class="hint num">{u.current} → {u.latest}</span></span>
        <button disabled={installing[u.id]} onclick={() => install(u)}>{installing[u.id] ? 'Updating…' : u.direct ? 'Update' : u.source === 'appstore' ? 'Open App Store' : 'Open app'}</button></div>{/each}</div>{/if}
  </div>
</div>

<style>
  .line { width: 100%; background: none; border-radius: 16px; text-align: left; font-weight: 400; }
  .noicon { width: 30px; height: 30px; border-radius: 8px; background: var(--oat); display: grid; place-items: center; font-weight: 600; }
  .parts { background: var(--nested); border-radius: 16px; margin: 0 12px 12px; }
  .end { justify-content: flex-end; }
</style>
