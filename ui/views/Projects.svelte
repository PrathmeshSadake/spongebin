<script>
  import ItemRow from '../parts/ItemRow.svelte'
  import { call } from '../lib/api.js'
  import { app, confirmRemoval, protect, toast } from '../lib/state.svelte.js'
  import { size, sum, count } from '../lib/fmt.js'
  import { t } from '../lib/i18n.js'
  let items = $state(null)
  let busy = $state(false)
  let kind = $state('all')
  const kinds = $derived([...new Set((items ?? []).map((i) => i.owner))])
  const shown = $derived((items ?? []).filter((i) => kind === 'all' || i.owner === kind))
  const picked = $derived(shown.filter((i) => i.selected))
  async function scan() {
    busy = true
    try { items = await call('scan_projects', { nodeOnly: false }); if (!kinds.includes(kind)) kind = 'all' } catch (e) { toast(e, true) }
    busy = false
  }
  async function go() {
    const gone = await confirmRemoval(picked, { onundo: scan })
    items = items.filter((i) => !gone.has(i.id))
    app.items = app.items.filter((i) => !gone.has(i.id))
  }
  async function keep(item) { if (await protect(item)) items = items.filter((i) => i.id !== item.id) }
</script>

<div class="view">
  <div class="head"><div class="grow"><h1>{t('Projects')}</h1><p class="muted">Folders your projects can make again: node_modules, target, dist, virtual environments and more.</p></div>
    {#if kinds.length > 1}<select bind:value={kind} aria-label="Type of folder"><option value="all">All types</option>{#each kinds as k}<option>{k}</option>{/each}</select>{/if}</div>
  <div class="body">
    {#if items?.length}
      <div class="panel">{#each shown as item (item.id)}<ItemRow {item} onprotect={keep} />{/each}</div>
    {:else}
      <div class="empty">
        {#if busy}<span class="spin"></span><p>Looking through your projects…</p>
        {:else if items}<p>No build folders found. Choose where to look in Settings, under Project folders.</p>
        {:else}<p>Finds build folders in your projects. Anything with files saved in Git is flagged and left unselected.</p><button class="primary big" onclick={scan}>{t('Scan')}</button>{/if}
      </div>
    {/if}
  </div>
  {#if items}<div class="foot"><span class="grow"><b class="num">{size(sum(picked))}</b> <span class="muted">selected, {count(picked.length, 'folder')}</span></span>
    <button onclick={scan} disabled={busy}>{busy ? t('Scanning…') : t('Scan again')}</button>
    <button class="primary" disabled={!picked.length || busy} onclick={go}>{t('Review and clean')}</button></div>{/if}
</div>
