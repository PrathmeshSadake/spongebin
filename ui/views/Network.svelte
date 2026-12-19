<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bones from '../parts/Bones.svelte'
  import Check from '../parts/Check.svelte'
  import Spark from '../parts/Spark.svelte'
  import { call } from '../lib/api.js'
  import { app, toast } from '../lib/state.svelte.js'
  import { size } from '../lib/fmt.js'
  let { active } = $props()
  const mac = $derived(app.info.platform === 'macos')
  let apps = $state(null)
  let speed = $state(null)
  let testing = $state(false)
  let low = $state(null)
  const rate = (v) => `${size(v)}/s`
  const mbit = (v) => (v / 1e6).toFixed(v < 1e8 ? 1 : 0)
  const top = $derived(Math.max(1, ...(apps ?? []).map((a) => a.down + a.up)))
  $effect(() => {
    if (!active || !mac) return
    let on = true
    call('low_latency').then((v) => (low = v))
    ;(async () => { while (on) { try { apps = await call('traffic') } catch (e) { apps ??= []; on = false; toast(e, true) } await new Promise((r) => setTimeout(r, 1500)) } })()
    return () => (on = false)
  })
  async function test() {
    testing = true
    try { speed = await call('speed_test') } catch (e) { toast(e, true) }
    testing = false
  }
  async function flip(v) {
    try { await call('set_low_latency', { on: v }) } catch (e) { toast(e, true) }
    low = await call('low_latency')
  }
</script>

<div class="view">
  <Head title="Network">What is using your connection right now.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Down" value={app.live ? rate(app.live.downRate) : null}><Spark data={app.log.down} format={rate} label="Download speed over the last minute" /></Stat>
      <Stat label="Up" value={app.live ? rate(app.live.upRate) : null}><Spark data={app.log.up} format={rate} label="Upload speed over the last minute" /></Stat>
      {#if mac}<Stat label="Speed test" value={testing ? null : speed ? mbit(speed.down) : 'Not run'} unit={speed && !testing ? 'Mbit/s down' : ''}
        note={testing ? 'Testing. This takes about 20 seconds.' : speed ? `${mbit(speed.up)} Mbit/s up${speed.latencyMs ? `, ${speed.latencyMs.toFixed(0)} ms` : ''}` : "Uses Apple's servers and some data"}>
        <div><button disabled={testing} onclick={test}>{testing ? 'Testing…' : speed ? 'Test again' : 'Run test'}</button></div></Stat>{/if}
    </div>
    {#if mac}
      <div class="sect"><h2>Traffic by app</h2></div>
      {#if !apps}<Bones rows={4} text="Measuring…" />
      {:else}<div class="panel">{#each apps as a (a.name)}
        <div class="row"><span class="name cut">{a.name}</span><span class="grow bar"><i class="take" style:width="{Math.max(1, ((a.down + a.up) / top) * 100)}%"></i></span><span class="num r">{rate(a.down)} <span class="muted">down</span></span><span class="num r">{rate(a.up)} <span class="muted">up</span></span></div>
        {:else}<div class="row">No app is using the network at the moment.</div>{/each}</div>{/if}
      {#if low != null}
        <div class="sect"><h2>Wi-Fi</h2></div>
        <div class="panel"><label class="row"><span class="grow">Low Latency<span class="hint">Helps with lag spikes in calls and games. AirDrop, AirPlay to nearby devices and Sidecar pause while it's on. macOS may turn it off again, and a restart always does.</span></span>
          <span class="hint">Needs password</span><Check checked={low} label="Wi-Fi Low Latency" onchange={flip} /></label></div>
      {/if}
    {/if}
  </div>
</div>
<style>
  .name { width: 190px; }
  .bar { height: 8px; }
  .r { width: 120px; text-align: right; }
</style>
