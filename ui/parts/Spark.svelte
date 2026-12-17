<script>
  // The last minute of one reading. Point at it to read a moment.
  let { data, max = null, format, label, what = '' } = $props()
  const W = 300, H = 56, N = 30
  let at = $state(null)
  const top = $derived(max ?? Math.max(1, ...data) * 1.1)
  const x = (i) => ((N - data.length + i) / (N - 1)) * W
  const y = (v) => H - 2 - (Math.min(v, top) / top) * (H - 4)
  const line = $derived(data.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join(''))
  function move(e) {
    const r = e.currentTarget.getBoundingClientRect()
    const i = Math.round(((e.clientX - r.left) / r.width) * (N - 1)) - (N - data.length)
    at = i >= 0 && i < data.length ? i : null
  }
</script>

<div class="spark">
  <svg viewBox="0 0 {W} {H}" preserveAspectRatio="none" role="img" aria-label={label} onmousemove={move} onmouseleave={() => (at = null)}>
    {#if data.length > 1}
      <path d={`${line}L${W} ${H}L${x(0)} ${H}Z`} fill="var(--oat)" opacity="0.55" />
      <path d={line} fill="none" stroke="var(--ink)" stroke-width="2" vector-effect="non-scaling-stroke" stroke-linejoin="round" stroke-linecap="round" />
    {/if}
    {#if at != null && at < data.length}<line x1={x(at)} x2={x(at)} y1="0" y2={H} stroke="var(--ink2)" vector-effect="non-scaling-stroke" />{/if}
  </svg>
  <span class="when num">{at != null && at < data.length ? `${format(data[at])}, ${(data.length - 1 - at) * 2} s ago` : what ? `${what}, last minute` : 'Last minute'}</span>
</div>

<style>
  svg { border-radius: 8px; display: block; width: 100%; height: 56px; }
  .when { font: 14px var(--serif); color: var(--ink2); }
</style>
