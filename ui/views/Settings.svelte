<script>
  import { call, pickFolder } from '../lib/api.js'
  import { app, saveSettings } from '../lib/state.svelte.js'
  import { short } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  const s = $derived(app.settings)
  const mac = $derived(app.info.platform === 'macos')
  const bin = $derived(mac ? 'Trash' : 'Recycle Bin')
  async function add(key) { const p = await pickFolder(); if (p && !s[key].includes(p)) saveSettings({ [key]: [...s[key], p] }) }
  const drop = (key, p) => saveSettings({ [key]: s[key].filter((x) => x !== p) })
</script>

{#snippet folders(key, empty)}
  <div class="panel">{#each s[key] as p}<div class="row"><span class="path grow">{short(p, app.info.home)}</span><button onclick={() => drop(key, p)}>{t('Remove')}</button></div>{:else}<div class="row"><span class="hint">{empty}</span></div>{/each}
    <div class="row"><button onclick={() => add(key)}>{t('Add folder')}…</button></div></div>
{/snippet}

<div class="view">
  <div class="head"><h1>{t('Settings')}</h1></div>
  <div class="body">
    <h2>Removing files</h2>
    <div class="panel">
      <label class="row"><span class="grow">Suggested way to remove files<span class="hint">You can still change it each time.</span></span>
        <select value={String(s.permanent)} onchange={(e) => saveSettings({ permanent: e.currentTarget.value === 'true' })}><option value="false">Move to {bin}</option><option value="true">Delete permanently</option></select></label>
      {#if mac}<label class="row"><span class="grow">Take a snapshot before each cleanup<span class="hint">Lets you restore the disk with Time Machine. The space isn't freed until macOS drops the snapshot, usually within a day.</span></span>
        <input type="checkbox" checked={s.snapshotBefore} onchange={(e) => saveSettings({ snapshotBefore: e.currentTarget.checked })} /></label>{/if}
      <label class="row"><span class="grow">Scan on a schedule<span class="hint">Opens the app and scans at 11:00. Nothing is removed until you say so.</span></span>
        <select value={s.schedule} onchange={(e) => saveSettings({ schedule: e.currentTarget.value })}><option value="off">Off</option><option value="weekly">Every Monday</option><option value="monthly">First of the month</option></select></label>
    </div>
    <h2>{t('Protected folders')}</h2>
    {@render folders('protected', 'Nothing yet. Add a folder here and the app will never remove it or anything inside it.')}
    <h2>{t('Project folders')}</h2>
    {@render folders('projectRoots', 'No folders, so node_modules and build folders won’t be found.')}
    <h2>General</h2>
    <div class="panel">
      <label class="row"><span class="grow">{t('Language')}</span><select value={s.language} onchange={(e) => saveSettings({ language: e.currentTarget.value })}><option value="en">English</option><option value="hi">हिन्दी (partial)</option></select></label>
      <label class="row"><span class="grow">{t('Appearance')}</span><select value={s.theme} onchange={(e) => saveSettings({ theme: e.currentTarget.value })}><option value="system">Match system</option><option value="light">Light</option><option value="dark">Dark</option></select></label>
      {#if mac}<div class="row"><span class="grow">Full Disk Access<span class="hint">{app.info.fullDiskAccess ? 'Allowed.' : 'Not allowed. Needed only to see Safari’s cache, the Trash and data inside sandboxed apps.'}</span></span>
        <button onclick={() => call('open_system', { what: 'access' })}>Open System Settings</button></div>{/if}
    </div>
    <p class="muted about">{app.info.brand.name} {app.info.brand.version}. {app.info.ruleCount} cleanup rules. No account, no tracking. It goes online only when you check for updates.</p>
  </div>
</div>

<style>.about { margin-top: 28px; font-size: 14px; }</style>
