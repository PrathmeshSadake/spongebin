<script>
  import Head from '../parts/Head.svelte'
  import Stat from '../parts/Stat.svelte'
  import Bars from '../parts/Bars.svelte'
  import Columns from '../parts/Columns.svelte'
  import Bones from '../parts/Bones.svelte'
  import ItemRow from '../parts/ItemRow.svelte'
  import { app, loadLarge, confirmRemoval, protect } from '../lib/state.svelte.js'
  import { size, sum, count, byAge } from '../lib/fmt.js'
  let { active } = $props()
  $effect(() => { if (active && !app.large) loadLarge() })
  const list = $derived(app.large ?? [])
  const wait = $derived(!app.large)
  const picked = $derived(list.filter((i) => i.selected))
  const old = $derived(list.filter((i) => i.note))
  const kinds = { Video: 'mov mp4 mkv avi m4v webm', Archives: 'zip gz tar 7z rar xz tgz zst', 'Disk images': 'dmg iso img vmdk qcow2 pkg', Databases: 'sql db sqlite dump', Audio: 'mp3 wav flac aiff m4a', Pictures: 'psd raw tiff png jpg heic ai', Documents: 'pdf key pptx docx', 'Models and data': 'gguf bin safetensors csv parquet json onnx pt' }
  const kindOf = (n) => { const e = n.split('.').pop().toLowerCase(); return Object.keys(kinds).find((k) => kinds[k].split(' ').includes(e)) ?? 'Other' }
  const types = $derived.by(() => {
    const m = {}
    for (const i of list) m[kindOf(i.name)] = (m[kindOf(i.name)] ?? 0) + i.size
    return Object.entries(m).map(([label, value]) => ({ label, value })).toSorted((a, b) => b.value - a.value)
  })
</script>

<div class="view">
  <Head title="Large files">Your own files over 50 MB. Nothing is selected for you.</Head>
  <div class="body">
    <div class="grid">
      <Stat label="Large files" value={wait ? null : size(sum(list))} note={wait ? 'Looking in your home folder…' : count(list.length, 'file')} />
      <Stat label="Not opened in 6 months" value={wait ? null : size(sum(old))} note={wait ? '' : count(old.length, 'file')} />
      <Stat label="Largest" value={wait ? null : size(list[0]?.size ?? 0)} note={list[0]?.name ?? ''} />
    </div>
    <div class="grid two">
      <Bars title="By type" rows={types} loading={wait} />
      <Columns title="Last changed" rows={byAge(list)} />
    </div>
    <div class="sect"><h2>All large files</h2></div>
    {#if wait}<Bones text="Looking for large files…" />
    {:else}<div class="panel">{#each list as item (item.id)}<ItemRow {item} onprotect={protect} />{:else}<div class="row">No files over 50 MB in your home folder. App data, photo libraries and cloud files aren't counted.</div>{/each}</div>{/if}
  </div>
  <div class="foot"><span class="grow"><b class="num">{size(sum(picked))}</b> <span class="muted">selected, {count(picked.length, 'file')}</span></span>
    <button onclick={loadLarge} disabled={app.busy.large}>{app.busy.large ? 'Scanning…' : 'Scan again'}</button>
    <button class="primary" disabled={!picked.length || app.busy.large} onclick={() => confirmRemoval(picked, { onundo: loadLarge })}>Review and remove</button></div>
</div>
