<script>
  import Check from './Check.svelte'
  import { call } from '../lib/api.js'
  import { app, toast } from '../lib/state.svelte.js'
  import { size, ago, short } from '../lib/fmt.js'
  let { item, title = item.name, owner = item.owner, onprotect = null, pickable = true } = $props()
  let open = $state(false)
</script>

<div class="item">
  <div class="row">
    {#if pickable}<Check checked={item.selected} label={`Select ${title}`} onchange={(v) => (item.selected = v)} />{/if}
    <button class="name grow" aria-expanded={open} onclick={() => (open = !open)}>
      <span class="cut">{title}</span>
      {#if owner && owner !== title}<span class="muted cut own">{owner}</span>{/if}
    </button>
    {#if item.note}<span class="tag">{item.note}</span>{/if}
    {#if item.safety === 'review' && !item.note}<span class="tag">Check first</span>{/if}
    {#if item.safety === 'risky'}<span class="tag">Can't be rebuilt</span>{/if}
    <span class="num size">{size(item.size)}</span>
  </div>
  {#if open}
    <div class="more">
      <p>{item.what} {item.rebuild}</p>
      {#if item.modified}<p class="muted">Last changed {ago(item.modified)}.</p>{/if}
      {#each item.paths.slice(0, 12) as p}<div class="path">{short(p, app.info?.home)}</div>{/each}
      {#if item.paths.length > 12}<div class="path">and {item.paths.length - 12} more</div>{/if}
      <div class="acts">
        <button onclick={() => call('reveal', { path: item.paths[0] }).catch((e) => toast(e, true))}>{app.info?.platform === 'windows' ? 'Show in Explorer' : 'Show in Finder'}</button>
        {#if onprotect}<button onclick={() => onprotect(item)}>Always keep this</button>{/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .name, .name:hover:not(:disabled) { background: none; padding: 0; min-height: 0; font-weight: 400; text-align: left; display: flex; gap: 8px; align-items: baseline; border-radius: 6px; }
  .name:hover > :first-child { text-decoration: underline; text-underline-offset: 3px; }
  .own { font-size: 12px; }
  .size { width: 80px; text-align: right; }
  .more { padding: 0 24px 18px 52px; display: grid; gap: 6px; }
  .more p { max-width: 66ch; user-select: text; -webkit-user-select: text; }
  .acts { display: flex; gap: 8px; margin-top: 8px; }
</style>
