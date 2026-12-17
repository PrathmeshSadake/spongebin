<script>
  import { app } from '../lib/state.svelte.js'
  import { size } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  let { gain = 0 } = $props()
  const total = $derived(app.info?.diskTotal || 1)
  const free = $derived(app.info?.diskFree || 0)
  const take = $derived(Math.min(gain, total - free))
  const pc = (n) => `${(n / total) * 100}%`
</script>

<div>
  <div class="figs">
    <div><span class="fig">{size(free)}</span><span class="cap">{t('free')}</span></div>
    {#if take > 0}
      <div class="after"><span class="fig">{size(free + take)}</span> <span class="cap">{t('free after cleaning')}</span></div>
    {/if}
    <span class="grow"></span>
    <span class="cap num">of {size(total)}</span>
  </div>
  <div class="bar" role="img" aria-label={`${size(total - free)} used, ${size(take)} of it selected for cleaning, ${size(free)} free`}>
    <i class="used" style:width={pc(total - free - take)}></i>
    <i class="take" style:width={pc(take)}></i>
  </div>
</div>

<style>
  .figs { display: flex; align-items: flex-end; gap: 28px; }
  .fig { display: block; font: 700 61px/1.1 var(--sans); letter-spacing: -0.02em; white-space: nowrap; }
  .after .fig { font: 400 68px/1 var(--serif); letter-spacing: -0.01em; }
  .cap { display: block; font: 16px/1.4 var(--serif); letter-spacing: 0; color: var(--ink2); }
  .bar { display: flex; height: 14px; margin-top: 18px; background: var(--soft); border-radius: 7px; gap: 3px; }
  .bar i { border-radius: 7px; }
  .bar i { transition: width 0.45s cubic-bezier(0.2, 0.8, 0.2, 1); }
  .used { background: var(--unticked); }
  .take { background: var(--ink); }
  @media (max-width: 960px) { .fig { font-size: 46px; } .after .fig { font-size: 51px; } }
</style>
