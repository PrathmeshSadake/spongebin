<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bones from '../parts/Bones.svelte'
  import Check from '../parts/Check.svelte'
  import { call } from '../lib/api.js'
  import { app, toast } from '../lib/state.svelte.js'
  let { active } = $props()
  let entries = $state(null)
  const list = $derived(entries ?? [])
  const scopes = [['user', 'Only for you'], ['all', 'For every user'], ['system', 'Background services']]
  $effect(() => { if (active && !entries) load() })
  async function load() { try { entries = await call('list_startup') } catch (e) { toast(e, true); entries = [] } }
  async function flip(e, on) {
    try { await call('set_startup', { id: e.id, on }); if (e.scope === 'system') toast('Takes effect after a restart') } catch (x) { toast(x, true) }
    load()
  }
  async function remove(e) {
    try { await call('remove_startup', { id: e.id }); toast(`${e.label} moved to the Trash. You can put it back from History.`) } catch (x) { toast(x, true) }
    load()
  }
</script>

<div class="view">
  <Head title="Startup">Programs that start on their own. Untick one to stop it from starting.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Start automatically" value={entries ? list.filter((e) => e.enabled).length : null} unit="of {list.length}" />
      <Stat label="Turned off" value={entries ? list.filter((e) => !e.enabled).length : null} />
      <Stat label="Program is gone" value={entries ? list.filter((e) => e.broken).length : null} note="Left behind by removed apps" />
    </div>
    {#if !entries}<Bones />{/if}
    {#each scopes as [scope, title]}
      {@const some = list.filter((e) => e.scope === scope)}
      {#if some.length}
        <div class="sect"><h2>{title}</h2></div>
        <div class="panel">{#each some as e (e.id)}
          <div class="row"><Check checked={e.enabled} label={`${e.label} starts automatically`} onchange={(v) => flip(e, v)} />
            <span class="grow"><span>{e.label}</span><span class="hint cut" title={e.program}>{e.program}</span></span>
            {#if e.broken}<span class="tag">Its program is gone</span>{/if}
            {#if e.removable}<button onclick={() => remove(e)}>Remove</button>{/if}</div>{/each}</div>
      {/if}
    {/each}
    <div class="sect"><h2>Login items</h2></div>
    <div class="panel"><div class="row"><span class="grow">Apps that open when you log in<span class="hint">{app.info.platform === 'windows' ? 'Windows' : 'macOS'} keeps this list in its own settings.</span></span>
      <button onclick={() => call('open_system', { what: 'login' })}>Open settings</button></div></div>
  </div>
</div>
