<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bones from '../parts/Bones.svelte'
  import { call } from '../lib/api.js'
  import { app, toast } from '../lib/state.svelte.js'
  let { active } = $props()
  let updates = $state(null)
  let checking = $state(false)
  let installing = $state({})
  const win = $derived(app.info.platform === 'windows')
  const sources = { brew: 'Homebrew', cask: 'Homebrew app', appstore: 'App Store', sparkle: 'Updates itself', winget: 'winget' }
  const here = $derived((updates ?? []).filter((u) => u.direct))
  $effect(() => { if (active && !updates && !checking) check() })
  async function check() {
    checking = true
    try { updates = await call('check_updates') } catch (e) { toast(e, true); updates ??= [] }
    checking = false
  }
  async function install(u) {
    installing[u.id] = true
    try { await call('install_update', { id: u.id, source: u.source }); if (u.direct) { updates = updates.filter((x) => x.id !== u.id || x.source !== u.source); toast(`${u.name} is up to date`) } } catch (e) { toast(e, true) }
    installing[u.id] = false
  }
</script>

<div class="view">
  <Head title="Updates">{win ? 'Newer versions according to winget.' : 'Newer versions from Homebrew, the App Store and each app’s own feed.'} This is the only page that goes online.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Available" value={updates ? updates.length : null} unit={updates?.length === 1 ? 'update' : 'updates'} note={checking ? 'Checking…' : 'Checked when you opened this page'} />
      <Stat label="Install from here" value={updates ? here.length : null} note={win ? 'Through winget' : 'Through Homebrew'} />
      <Stat label="Open the app or store" value={updates ? updates.length - here.length : null} note="These install their own updates" />
    </div>
    <div class="sect"><h2 class="grow">Newer versions</h2><button onclick={check} disabled={checking}>{checking ? 'Checking…' : 'Check again'}</button></div>
    {#if !updates}<Bones text="Checking for newer versions…" />
    {:else}<div class="panel">{#each updates as u (u.source + u.id)}
      <div class="row"><span class="grow"><b>{u.name}</b> <span class="muted">{sources[u.source]}</span><span class="hint num">{u.current} → {u.latest}</span></span>
        <button disabled={installing[u.id]} onclick={() => install(u)}>{installing[u.id] ? 'Updating…' : u.direct ? 'Update' : u.source === 'appstore' ? 'Open App Store' : 'Open app'}</button></div>
      {:else}<div class="row">Every app that can be checked is up to date.</div>{/each}</div>{/if}
  </div>
</div>
