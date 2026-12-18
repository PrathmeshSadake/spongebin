<script>
  import ItemRow from '../parts/ItemRow.svelte'
  import { call } from '../lib/api.js'
  import { confirmRemoval, protect, toast } from '../lib/state.svelte.js'
  import { size, sum, count } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  let tab = $state('large')
  let data = $state({ large: null, dup: null })
  let busy = $state(false)
  const list = $derived(data[tab])
  const picked = $derived((list ?? []).filter((i) => i.selected))
  const sets = $derived.by(() => {
    const m = new Map()
    for (const i of data.dup ?? []) m.set(i.set, [...(m.get(i.set) ?? []), i])
    return [...m.values()].filter((s) => s.length > 1)
  })
  async function scan() {
    const k = tab
    busy = true
    try { data[k] = await call('scan_files', { duplicates: k === 'dup' }) } catch (e) { toast(e, true) }
    busy = false
  }
  async function go() {
    const k = tab
    const gone = await confirmRemoval(picked, { onundo: scan })
    data[k] = data[k].filter((i) => !gone.has(i.id))
  }
  async function keep(item) { if (await protect(item)) data[tab] = data[tab].filter((i) => i.id !== item.id) }
  const extras = () => sets.forEach((s) => s.forEach((i, n) => (i.selected = n > 0)))
</script>

<div class="view">
  <div class="head"><div class="grow"><h1>{t('Large files')}</h1><p class="muted">{tab === 'large' ? 'Your own files over 100 MB. Nothing is selected for you.' : 'Files over 1 MB with exactly the same contents. One copy always stays.'}</p></div>
    {#if tab === 'dup' && sets.length}<button onclick={extras}>Select all but the oldest</button>{/if}
    <div class="tabs"><button aria-pressed={tab === 'large'} disabled={busy} onclick={() => (tab = 'large')}>Large</button><button aria-pressed={tab === 'dup'} disabled={busy} onclick={() => (tab = 'dup')}>Duplicates</button></div></div>
  <div class="body">
    {#if busy}<div class="empty"><span class="spin"></span><p>{tab === 'dup' ? 'Comparing file contents. This can take a few minutes.' : 'Looking for large files…'}</p></div>
    {:else if !list}<div class="empty"><p>Looks in your home folder. App data, photo libraries, cloud files and packages are left out.</p><button class="primary big" onclick={scan}>{tab === 'dup' ? 'Find duplicates' : 'Find large files'}</button></div>
    {:else if !list.length || (tab === 'dup' && !sets.length)}<div class="empty"><p>None found.</p></div>
    {:else if tab === 'large'}<div class="panel">{#each list as item (item.id)}<ItemRow {item} onprotect={keep} />{/each}</div>
    {:else}{#each sets as s (s[0].set)}<div class="panel">{#each s as item (item.id)}<ItemRow {item} onprotect={keep} />{/each}</div>{/each}{/if}
  </div>
  {#if list}<div class="foot"><span class="grow"><b class="num">{size(sum(picked))}</b> <span class="muted">selected, {count(picked.length, 'file')}</span></span>
    <button onclick={scan} disabled={busy}>{t('Scan again')}</button><button class="primary" disabled={!picked.length || busy} onclick={go}>Review and remove</button></div>{/if}
</div>
