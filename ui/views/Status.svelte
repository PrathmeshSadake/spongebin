<script>
  import Spark from '../parts/Spark.svelte'
  import { call } from '../lib/api.js'
  import { size } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  let { active } = $props()
  let s = $state(null)
  let log = $state({ cpu: [], mem: [], down: [], up: [], read: [], write: [] })
  let by = $state('memory')
  $effect(() => {
    if (!active) return
    let on = true
    ;(async () => {
      while (on) {
        try {
          const n = await call('live')
          s = n
          const add = (k, v) => { log[k] = [...log[k].slice(-29), v] }
          add('cpu', n.cpu); add('mem', n.memoryUsed); add('down', n.downRate); add('up', n.upRate); add('read', n.readRate); add('write', n.writeRate)
        } catch {}
        await new Promise((r) => setTimeout(r, 2000))
      }
    })()
    return () => (on = false)
  })
  const pct = (v) => `${v.toFixed(0)}%`
  const rate = (v) => `${size(v)}/s`
  const up = $derived.by(() => { if (!s) return ''; const d = Math.floor(s.uptime / 86400), h = Math.floor((s.uptime % 86400) / 3600); return d ? `${d} d ${h} h` : `${h} h ${Math.floor((s.uptime % 3600) / 60)} min` })
  const top = $derived((s?.processes ?? []).toSorted((a, b) => b[by] - a[by]).slice(0, 8))
</script>

<div class="view">
  <div class="head"><div class="grow"><h1>{t('Status')}</h1>{#if s}<p class="muted">{s.chip}, {s.os}. Up for {up}.</p>{/if}</div></div>
  <div class="body">
    {#if !s}<div class="empty"><span class="spin"></span></div>{:else}
    <div class="grid">
      <section class="panel card"><h2>{t('Processor')}</h2><div class="v">{pct(s.cpu)}</div><Spark data={log.cpu} max={100} format={pct} label="Processor use over the last minute" />
        <div class="cores" role="img" aria-label={`${s.cores.length} cores`}>{#each s.cores as c, i}<span title={`Core ${i + 1}: ${pct(c)}`}><i style:height="{Math.max(4, c)}%"></i></span>{/each}</div>
        <p class="muted">{[s.temperature && `${s.temperature.toFixed(0)} °C`, s.gpu != null && `Graphics ${pct(s.gpu)}`].filter(Boolean).join(', ') || `${s.cores.length} cores`}</p></section>
      <section class="panel card"><h2>{t('Memory')}</h2><div class="v">{size(s.memoryUsed)} <small>of {size(s.memoryTotal)}</small></div><Spark data={log.mem} max={s.memoryTotal} format={size} label="Memory use over the last minute" />
        <p class="muted">{size(s.swapUsed)} moved to disk (swap)</p></section>
      <section class="panel card"><h2>{t('Network')}</h2><div class="v">{rate(s.downRate)} <small>down</small></div><Spark data={log.down} format={rate} what="Downloads" label="Download speed over the last minute" /><p class="muted">Sending {rate(s.upRate)}</p></section>
      <section class="panel card"><h2>{t('Disk')}</h2><div class="v">{size(s.diskFree)} <small>free of {size(s.diskTotal)}</small></div><Spark data={log.write} format={rate} what="Writes" label="Disk writes over the last minute" /><p class="muted">Writing {rate(s.writeRate)}, reading {rate(s.readRate)}</p></section>
      {#if s.battery}<section class="panel card"><h2>{t('Battery')}</h2><div class="v">{pct(s.battery.percent)} <small>{s.battery.charging ? 'charging' : ''}</small></div>
        <p class="muted">{[s.battery.health && `Holds ${pct(s.battery.health)} of its original charge`, s.battery.cycles != null && `${s.battery.cycles} cycles`].filter(Boolean).join(', ')}</p></section>{/if}
    </div>
    <div class="procs"><h2 class="grow">Busiest apps</h2><div class="tabs"><button aria-pressed={by === 'memory'} onclick={() => (by = 'memory')}>Memory</button><button aria-pressed={by === 'cpu'} onclick={() => (by = 'cpu')}>Processor</button></div></div>
    <div class="panel">{#each top as p (p.name)}<div class="row"><span class="grow cut">{p.name}</span><span class="num muted">{p.cpu.toFixed(1)}%</span><span class="num sz">{size(p.memory)}</span></div>{/each}</div>
    {/if}
  </div>
</div>

<style>
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(270px, 1fr)); gap: 12px; }
  .panel.card { margin: 0; padding: 22px 24px; display: grid; gap: 8px; align-content: start; }
  .card h2 { font-size: 15px; }
  .card p { font-size: 14px; }
  .v { font: 400 34px/1.1 var(--serif); letter-spacing: -0.01em; font-variant-numeric: tabular-nums; }
  .v small { font-size: 16px; color: var(--ink2); letter-spacing: 0; }
  .cores { display: flex; gap: 3px; height: 26px; }
  .cores span { flex: 1; max-width: 18px; display: flex; align-items: flex-end; background: var(--soft); border-radius: 5px; overflow: hidden; }
  .cores i { width: 100%; background: var(--ink); transition: height 0.4s; }
  .procs { display: flex; align-items: center; margin: 32px 0 12px; }
  .sz { width: 80px; text-align: right; }
</style>
