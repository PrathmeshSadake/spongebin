<script>
  import Spark from '../parts/Spark.svelte'
  import Head from '../parts/Head.svelte'
  import Bones from '../parts/Bones.svelte'
  import Icon from '../parts/Icon.svelte'
  import { call } from '../lib/api.js'
  import { explain } from '../lib/explain.js'
  import { app, saveSettings } from '../lib/state.svelte.js'
  import { size } from '../lib/fmt.js'
  const s = $derived(app.live)
  const log = $derived(app.log)
  let { active } = $props()
  let by = $state('memory')
  let open = $state(null)
  let devices = $state([])
  $effect(() => {
    if (!active) return
    const read = () => call('bluetooth').then((d) => (devices = d)).catch(() => {})
    read()
    const t = setInterval(read, 60000)
    return () => clearInterval(t)
  })
  const pins = $derived(app.settings.pinned)
  const pin = (n) => saveSettings({ pinned: pins.includes(n) ? pins.filter((p) => p !== n) : [...pins, n] })
  const extra = $derived(s ? [s.temperature && `${s.temperature.toFixed(0)} °C`, s.gpu != null && `Graphics ${pct(s.gpu)}`, s.maxMhz > 500 && `Up to ${(s.maxMhz / 1000).toFixed(1)} GHz`].filter(Boolean) : [])
  const pct = (v) => `${v.toFixed(0)}%`
  const rate = (v) => `${size(v)}/s`
  const up = $derived.by(() => { if (!s) return ''; const d = Math.floor(s.uptime / 86400), h = Math.floor((s.uptime % 86400) / 3600); return d ? `${d} d ${h} h` : `${h} h ${Math.floor((s.uptime % 3600) / 60)} min` })
  const top = $derived((s?.processes ?? []).toSorted((a, b) => pins.includes(b.name) - pins.includes(a.name) || b[by] - a[by]).slice(0, 8 + pins.length))
</script>

<div class="view">
  <Head title="Health">{s ? `${s.chip}, ${s.os}. Up for ${up}.` : 'Reading sensors…'}</Head>
  <div class="body">
    {#if !s}<Bones />{:else}
    <div class="grid">
      <section class="panel card"><h2>Processor</h2><div class="v">{pct(s.cpu)}</div><Spark data={log.cpu} max={100} format={pct} label="Processor use over the last minute" />
        <div class="cores" role="img" aria-label={`${s.cores.length} cores`}>{#each s.cores as c, i}<span title={`Core ${i + 1}: ${pct(c)}`}><i style:height="{Math.max(4, c)}%"></i></span>{/each}</div>
        <p class="muted">{extra.join(', ') || `${s.cores.length} cores`}</p></section>
      <section class="panel card"><h2>Memory</h2><div class="v">{size(s.memoryUsed)} <small>of {size(s.memoryTotal)}</small></div><Spark data={log.mem} max={s.memoryTotal} format={size} label="Memory use over the last minute" />
        <p class="muted">{size(s.swapUsed)} moved to disk (swap)</p></section>
      <section class="panel card"><h2>Network</h2><div class="v">{rate(s.downRate)} <small>down</small></div><Spark data={log.down} format={rate} what="Downloads" label="Download speed over the last minute" /><p class="muted">Sending {rate(s.upRate)}</p></section>
      <section class="panel card"><h2>Disk</h2><div class="v">{size(s.diskFree)} <small>free of {size(s.diskTotal)}</small></div><Spark data={log.write} format={rate} what="Writes" label="Disk writes over the last minute" /><p class="muted">Writing {rate(s.writeRate)}, reading {rate(s.readRate)}</p></section>
      {#if s.battery}<section class="panel card"><h2>Battery</h2><div class="v">{pct(s.battery.percent)} <small>{s.battery.charging ? 'charging' : ''}</small></div>
        <p class="muted">{[s.battery.health && `Holds ${pct(s.battery.health)} of its original charge`, s.battery.cycles != null && `${s.battery.cycles} cycles`].filter(Boolean).join(', ')}</p></section>{/if}
      {#if s.watts || s.fans.length}<section class="panel card"><h2>Power and fans</h2><div class="v">{s.watts ? `${s.watts.toFixed(1)} W` : '–'} <small>whole computer</small></div>
        <p class="muted">{s.fans.length ? s.fans.map((f, i) => `${s.fans.length > 1 ? `Fan ${i + 1}` : 'Fan'}: ${f < 10 ? 'off' : `${f.toLocaleString()} rpm`}`).join(', ') : 'This Mac has no fan'}</p></section>{/if}
      {#if devices.length}<section class="panel card"><h2>Bluetooth batteries</h2>{#each devices as d}<div><b>{d.name}</b><span class="hint">{d.levels.map(([n, v]) => (n === 'Battery' ? `${v}%` : `${n} ${v}%`)).join(', ')}</span></div>{/each}</section>{/if}
    </div>
    <div class="sect"><h2 class="grow">Busiest apps</h2><div class="tabs"><button aria-pressed={by === 'memory'} onclick={() => (by = 'memory')}>Memory</button><button aria-pressed={by === 'cpu'} onclick={() => (by = 'cpu')}>Processor</button></div></div>
    <div class="panel">{#each top as p (p.name)}<div class="row proc"><button class="pin" class:on={pins.includes(p.name)} aria-pressed={pins.includes(p.name)} title={pins.includes(p.name) ? 'Unpin' : 'Keep at the top'} aria-label={`Pin ${p.name}`} onclick={() => pin(p.name)}><Icon name="pin" size={16} /></button>
      <button class="who grow" aria-expanded={open === p.name} onclick={() => (open = open === p.name ? null : p.name)}><span class="cut">{p.name}</span>{#if open === p.name}<span class="hint">{explain(p)}</span>{/if}</button>
      <span class="num muted">{p.cpu.toFixed(1)}%</span><span class="num sz">{size(p.memory)}</span></div>{/each}</div>
    {/if}
  </div>
</div>

<style>
  .pin { background: none; padding: 5px; min-height: 0; color: var(--ink2); opacity: 0.45; margin-left: -6px; }
  .pin.on, .pin:hover { opacity: 1; color: var(--ink); }
  .who, .who:hover:not(:disabled) { background: none; padding: 0; min-height: 0; text-align: left; font-weight: 400; white-space: normal; border-radius: 6px; }
  .cores { display: flex; gap: 3px; height: 26px; }
  .cores span { flex: 1; max-width: 18px; display: flex; align-items: flex-end; background: var(--soft); border-radius: 5px; overflow: hidden; }
  .cores i { width: 100%; background: var(--ink); transition: height 0.4s; }
  .sz { width: 80px; text-align: right; }
</style>
