<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bars from '../parts/Bars.svelte'
  import Bones from '../parts/Bones.svelte'
  import ToolCard from '../parts/ToolCard.svelte'
  import { app, loadTools } from '../lib/state.svelte.js'
  import { size } from '../lib/fmt.js'
  let { active } = $props()
  let find = $state('')
  $effect(() => { if (active && !app.tools) loadTools() })
  const list = $derived((app.tools ?? []).filter((t) => t.source !== 'gone'))
  const wait = $derived(!app.tools)
  const total = (l) => l.reduce((a, t) => a + t.size, 0)
  const brew = $derived(list.filter((t) => t.source === 'brew'))
  const js = $derived(list.filter((t) => t.source === 'npm' || t.source === 'bun'))
  const shown = $derived(list.filter((t) => t.name.toLowerCase().includes(find.toLowerCase())).toSorted((a, b) => b.size - a.size))
</script>

<div class="view">
  <Head title="Command line">Tools from Homebrew, npm and Bun. Packages that others depend on aren't listed.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Installed" value={wait ? null : list.length} unit="tools" note={wait ? '' : size(total(list))} />
      <Stat label="Homebrew" value={wait ? null : brew.length} note={wait ? '' : size(total(brew))} />
      <Stat label="npm and Bun" value={wait ? null : js.length} note={wait ? '' : size(total(js))} />
    </div>
    <Bars title="Largest tools" rows={list.toSorted((a, b) => b.size - a.size).slice(0, 6).map((t) => ({ key: t.id, label: t.name, value: t.size }))} loading={wait} />
    <div class="sect"><h2 class="grow">All tools</h2><input type="search" placeholder="Find a tool" aria-label="Find a tool" bind:value={find} /><button disabled={app.busy.tools} onclick={loadTools}>Refresh</button></div>
    {#if wait}<Bones text="Looking for command-line tools…" />
    {:else}<div class="cards">{#each shown as t (t.id)}<ToolCard tool={t} />{:else}<div class="panel"><div class="row">No tools found.</div></div>{/each}</div>{/if}
  </div>
</div>
