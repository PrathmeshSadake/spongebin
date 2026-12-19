<script>
  // Horizontal bars, longest first. `part` fills the dark share of a bar, when only some of it is selected.
  import { size } from '../lib/fmt.js'
  let { title, hint = '', rows, format = size, loading = false } = $props()
  const top = $derived(Math.max(1, ...rows.map((r) => r.value)))
</script>
<section class="panel card wide">
  <div class="t"><h2 class="grow">{title}</h2>{#if hint}<span class="hint">{hint}</span>{/if}</div>
  {#if loading && !rows.length}
    {#each [90, 70, 55, 40, 25] as w}<div class="line"><span class="bone" style:width="70%"></span><span class="bone" style:width="{w}%"></span><span class="bone"></span></div>{/each}
  {:else}
    {#each rows as r (r.key ?? r.label)}
      <div class="line" title={`${r.label}: ${format(r.value)}${r.part != null ? `, ${format(r.part)} selected` : ''}`}>
        <span class="cut">{r.label}</span>
        <span class="track"><i class="all" class:solid={r.part == null} style:width="{Math.max(0.6, (r.value / top) * 100)}%">{#if r.part}<i class="part" style:width="{(r.part / r.value) * 100}%"></i>{/if}</i></span>
        <span class="num val">{format(r.value)}</span>
      </div>
    {:else}<p>Nothing to show here right now.</p>{/each}
  {/if}
</section>
<style>
  .wide { margin-bottom: 12px !important; }
  .t { display: flex; align-items: baseline; margin-bottom: 4px; }
  .line { display: grid; grid-template-columns: minmax(110px, 26%) 1fr 78px; gap: 14px; align-items: center; min-height: 24px; }
  .track { display: flex; height: 12px; }
  .all { display: block; border-radius: 6px; background: var(--unticked); overflow: hidden; transition: width 0.45s cubic-bezier(0.2, 0.8, 0.2, 1); }
  .all.solid { background: var(--ink); }
  .part { display: block; height: 100%; border-radius: 6px; background: var(--ink); transition: width 0.3s; }
  .val { text-align: right; }
</style>
