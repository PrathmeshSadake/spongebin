<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bars from '../parts/Bars.svelte'
  import Bones from '../parts/Bones.svelte'
  import ItemRow from '../parts/ItemRow.svelte'
  import { app, loadDuplicates, confirmRemoval, protect } from '../lib/state.svelte.js'
  import { size, sum, count } from '../lib/fmt.js'
  let { active } = $props()
  $effect(() => { if (active && !app.duplicates) loadDuplicates() })
  const list = $derived(app.duplicates ?? [])
  const wait = $derived(!app.duplicates)
  const picked = $derived(list.filter((i) => i.selected))
  const sets = $derived.by(() => {
    const m = new Map()
    for (const i of list) m.set(i.set, [...(m.get(i.set) ?? []), i])
    return [...m.values()].filter((s) => s.length > 1)
  })
  const extra = (s) => sum(s) - Math.max(...s.map((i) => i.size))
  const waste = $derived(sets.reduce((a, s) => a + extra(s), 0))
  const extras = () => sets.forEach((s) => s.forEach((i, n) => (i.selected = n > 0)))
</script>

<div class="view">
  <Head title="Duplicates">Files over 1 MB with exactly the same contents. One copy always stays.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Extra copies" value={wait ? null : size(waste)} note={wait ? 'Comparing contents. This can take a few minutes.' : 'What you could free'} />
      <Stat label="Files with copies" value={wait ? null : sets.length} />
      <Stat label="Most wasteful" value={wait ? null : size(sets.length ? extra(sets[0]) : 0)} note={sets[0]?.[0].name ?? ''} />
    </div>
    <Bars title="Most space in extra copies" rows={sets.slice(0, 7).map((s) => ({ key: s[0].set, label: s[0].name, value: extra(s) }))} loading={wait} />
    <div class="sect"><h2 class="grow">All sets</h2>{#if sets.length}<button onclick={extras}>Select all but the oldest</button>{/if}</div>
    {#if wait}<Bones text="Comparing file contents…" />
    {:else}{#each sets as s (s[0].set)}<div class="panel">{#each s as item (item.id)}<ItemRow {item} onprotect={protect} />{/each}</div>{:else}<div class="panel"><div class="row">No duplicates found in your home folder.</div></div>{/each}{/if}
  </div>
  <div class="foot"><span class="grow"><b class="num">{size(sum(picked))}</b> <span class="muted">selected, {count(picked.length, 'file')}</span></span>
    <button onclick={loadDuplicates} disabled={app.busy.duplicates}>{app.busy.duplicates ? 'Comparing…' : 'Scan again'}</button>
    <button class="primary" disabled={!picked.length || app.busy.duplicates} onclick={() => confirmRemoval(picked, { onundo: loadDuplicates })}>Review and remove</button></div>
</div>
