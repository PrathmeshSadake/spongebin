<script>
  // Upright columns for things in a fixed order, such as age or date.
  import { size } from '../lib/fmt.js'
  let { title, rows, format = size, note = '' } = $props()
  const top = $derived(Math.max(1, ...rows.map((r) => r.value)))
</script>
<section class="panel card">
  <h2>{title}</h2>
  <div class="cols" role="img" aria-label={rows.map((r) => `${r.label}: ${format(r.value)}`).join(', ')}>
    {#each rows as r}<div class="col" title={`${r.label}: ${format(r.value)}`}>
      <span class="num n">{r.value ? format(r.value) : ''}</span><i class:zero={!r.value} style:height="{Math.max(3, (r.value / top) * 84)}px"></i><span class="lab">{r.label}</span></div>{/each}
  </div>
  {#if note}<p>{note}</p>{/if}
</section>
<style>
  .cols { display: flex; gap: 10px; align-items: flex-end; min-height: 134px; }
  .col { flex: 1; min-width: 0; display: grid; justify-items: center; gap: 5px; }
  .col i { width: 100%; max-width: 46px; border-radius: 6px; background: var(--ink); transition: height 0.4s; }
  .col i.zero { background: var(--unticked); }
  .n, .lab { font-size: 12px; color: var(--ink2); white-space: nowrap; }
</style>
