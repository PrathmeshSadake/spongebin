<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bars from '../parts/Bars.svelte'
  import Bones from '../parts/Bones.svelte'
  import ItemRow from '../parts/ItemRow.svelte'
  import ToolCard from '../parts/ToolCard.svelte'
  import { app, scan, loadTools, confirmRemoval, protect } from '../lib/state.svelte.js'
  import { size, sum, count } from '../lib/fmt.js'
  let { active } = $props()
  $effect(() => { if (active && !app.tools) loadTools() })
  const items = $derived(app.items.filter((i) => i.group === 'ai'))
  const kind = (i) => i.rule.endsWith('-worktrees') ? 'trees' : /old-versions/.test(i.rule) ? 'old' : i.safety === 'safe' ? 'cache' : /session|archived|history|tmp/.test(i.rule) ? 'sessions' : 'models'
  const sections = [
    ['cache', 'Caches', 'Rebuilt as you use the tool. Selected for you.'],
    ['old', 'Old versions', 'The newest version is never listed.'],
    ['sessions', 'Old sessions', 'Conversations you haven’t touched for a while. Your call.'],
    ['trees', 'Worktrees', 'Working copies made by agents. Git is asked whether anything in them would be lost.'],
    ['models', 'Models and downloads', 'Large files that have to be downloaded again.'],
  ]
  const of = (k) => items.filter((i) => kind(i) === k)
  const picked = $derived(items.filter((i) => i.selected))
  const tools = $derived((app.tools ?? []).filter((t) => t.ai))
  const idle = $derived(tools.filter((t) => t.source === 'gone' || (t.lastUsed && Date.now() / 1000 - t.lastUsed > 30 * 86400)))
  const wait = $derived(app.scanning && !app.groupsDone.includes('ai'))
  const both = (t) => t.size + t.dataSize
  // Two copies of a tool share their data, so it counts once.
  const bars = $derived.by(() => {
    const m = new Map()
    for (const t of tools) { const e = m.get(t.name) ?? { label: t.name, p: 0, d: t.dataSize }; e.p += t.size; m.set(t.name, e) }
    return [...m.values()].map((e) => ({ label: e.label, value: e.p + e.d })).toSorted((a, b) => b.value - a.value).slice(0, 7)
  })
</script>

<div class="view">
  <Head title="AI tools">Caches, old sessions and unused assistants. Settings and sign-ins stay unless you uninstall a tool.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Caches" value={wait ? null : size(sum(of('cache')))} note="Safe to clear" />
      <Stat label="Sessions and worktrees" value={wait ? null : size(sum([...of('sessions'), ...of('trees')]))} note={wait ? '' : `${count(of('sessions').length + of('trees').length, 'entry', 'entries')} to review`} />
      <Stat label="Not used for a month" value={app.tools ? idle.length : null} unit={app.tools ? `of ${count(tools.length, 'tool')}` : ''} note={app.tools ? `${size(idle.reduce((a, t) => a + both(t), 0))} with their data` : ''} />
    </div>
    <Bars title="Space per tool, with its data" rows={bars} loading={!app.tools} />
    {#each sections as [k, title, hint]}
      {@const list = of(k)}
      {#if list.length}<div class="sect"><h2 class="grow">{title}<span class="hint">{hint}</span></h2><span class="num muted">{size(sum(list))}</span></div>
        <div class="panel">{#each list as item (item.id)}<ItemRow {item} onprotect={protect} />{/each}</div>{/if}
    {/each}
    <div class="sect"><h2>Installed assistants<span class="hint">Uninstall one together with its sessions and settings.</span></h2></div>
    {#if !app.tools}<Bones text="Looking for command-line tools…" />
    {:else}<div class="cards">{#each tools as t (t.id)}<ToolCard tool={t} />{:else}<div class="panel"><div class="row">No AI command-line tools found.</div></div>{/each}</div>{/if}
  </div>
  <div class="foot"><span class="grow"><b class="num">{size(sum(picked))}</b> <span class="muted">selected, {count(picked.length, 'item')}</span></span>
    <button disabled={app.scanning} onclick={() => { scan(); loadTools() }}>{app.scanning ? 'Scanning…' : 'Scan again'}</button>
    <button class="primary" disabled={!picked.length || app.scanning} onclick={() => confirmRemoval(picked, { onundo: scan })}>Review and clean</button></div>
</div>
