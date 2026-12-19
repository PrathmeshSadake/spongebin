<script>
  import Head from '../parts/Head.svelte'
  import Icon from '../parts/Icon.svelte'
  import { call, pickFolder } from '../lib/api.js'
  import { app, saveSettings } from '../lib/state.svelte.js'
  import { short } from '../lib/fmt.js'
  const themes = [['light', 'Light', 'sun'], ['dark', 'Dark', 'moon'], ['system', 'Auto', 'screen']]
  const s = $derived(app.settings)
  const mac = $derived(app.info.platform === 'macos')
  const bin = $derived(mac ? 'Trash' : 'Recycle Bin')
  async function add(key) { const p = await pickFolder(); if (p && !s[key].includes(p)) saveSettings({ [key]: [...s[key], p] }) }
  const drop = (key, p) => saveSettings({ [key]: s[key].filter((x) => x !== p) })
</script>

{#snippet folders(key, empty)}
  <div class="panel">{#each s[key] as p}<div class="row"><span class="path grow">{short(p, app.info.home)}</span><button onclick={() => drop(key, p)}>Remove</button></div>{:else}<div class="row"><span class="hint">{empty}</span></div>{/each}
    <div class="row"><button onclick={() => add(key)}>Add folder…</button></div></div>
{/snippet}

<div class="view">
  <Head title="Settings">How files are removed, what's protected, and how the app looks.</Head>
  <div class="body">
    <h2>You</h2>
    <div class="panel"><label class="row"><span class="grow">What should we call you?<span class="hint">Used for the greeting on the home screen. It stays on this computer.</span></span>
      <input type="text" maxlength="40" placeholder="Your name" value={s.name} onchange={(e) => saveSettings({ name: e.currentTarget.value.trim() })} onkeydown={(e) => { if (e.key === 'Enter') e.currentTarget.blur() }} /></label></div>
    <h2>Removing files</h2>
    <div class="panel">
      <label class="row"><span class="grow">Suggested way to remove files<span class="hint">You can still change it each time.</span></span>
        <select value={String(s.permanent)} onchange={(e) => saveSettings({ permanent: e.currentTarget.value === 'true' })}><option value="false">Move to {bin}</option><option value="true">Delete permanently</option></select></label>
      {#if mac}<label class="row"><span class="grow">Take a snapshot before each cleanup<span class="hint">Lets you restore the disk with Time Machine. The space isn't freed until macOS drops the snapshot, usually within a day.</span></span>
        <input type="checkbox" checked={s.snapshotBefore} onchange={(e) => saveSettings({ snapshotBefore: e.currentTarget.checked })} /></label>{/if}
      <label class="row"><span class="grow">Scan on a schedule<span class="hint">Opens the app and scans at 11:00. Nothing is removed until you say so.</span></span>
        <select value={s.schedule} onchange={(e) => saveSettings({ schedule: e.currentTarget.value })}><option value="off">Off</option><option value="weekly">Every Monday</option><option value="monthly">First of the month</option></select></label>
    </div>
    <h2>Pages</h2>
    <div class="panel">
      <label class="row"><span class="grow">Show the AI tools page<span class="hint">Under Clean. Turning it off doesn't change what gets scanned.</span></span><input type="checkbox" checked={!s.hideAi} onchange={(e) => saveSettings({ hideAi: !e.currentTarget.checked })} /></label>
      {#if mac}<label class="row"><span class="grow">Quick uninstall<span class="hint">The bin button on the Apps page removes the app and its own files without asking. You can still put them back.</span></span><input type="checkbox" checked={s.quickUninstall} onchange={(e) => saveSettings({ quickUninstall: e.currentTarget.checked })} /></label>{/if}
    </div>
    <h2>Protected folders</h2>
    {@render folders('protected', 'Nothing yet. Add a folder here and the app will never remove it or anything inside it.')}
    <h2>Project folders</h2>
    {@render folders('projectRoots', 'No folders, so node_modules and build folders won’t be found.')}
    <h2>General</h2>
    <div class="panel">
      <div class="row"><span class="grow">Appearance<span class="hint">Auto follows your system.</span></span>
        <div class="themes" role="group" aria-label="Appearance">{#each themes as [id, label, icon]}<button aria-pressed={s.theme === id} onclick={() => saveSettings({ theme: id })}><Icon name={icon} />{label}</button>{/each}</div></div>
      {#if mac}<div class="row"><span class="grow">Full Disk Access<span class="hint">{app.info.fullDiskAccess ? 'Allowed.' : 'Not allowed. Needed only to see Safari’s cache, the Trash and data inside sandboxed apps.'}</span></span>
        <button onclick={() => call('open_system', { what: 'access' })}>Open System Settings</button></div>{/if}
    </div>
  </div>
</div>

<style>
  .themes { display: flex; gap: 4px; background: var(--soft); border-radius: 14px; padding: 4px; }
  .themes button { display: flex; align-items: center; gap: 8px; background: none; color: var(--ink2); padding: 6px 14px; border-radius: 10px; }
  .themes button[aria-pressed='true'] { background: var(--ink); color: var(--page); font-weight: 600; }</style>
