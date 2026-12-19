<script>
  import Icon from './Icon.svelte'
  import { app } from '../lib/state.svelte.js'
  import { size, ago } from '../lib/fmt.js'
  let { tool: t } = $props()
  const from = { brew: 'Homebrew', npm: 'npm', bun: 'Bun', file: 'Own installer', gone: 'Not installed, data left' }
</script>
<article>
  <span class="face" aria-hidden="true"><Icon name={t.ai ? 'spark' : 'prompt'} size={20} /></span>
  <div class="grow">
    <h3 class="cut" title={t.name}>{t.name}</h3>
    <div class="hint cut">{from[t.source]}{t.version ? `, ${t.version}` : ''}</div>
    <div class="hint cut">{t.lastUsed ? `Last used ${ago(t.lastUsed)}` : ''}</div>
    <div class="nums num"><b>{size(t.size + t.dataSize)}</b>{#if t.dataSize}<span class="muted">{size(t.size)} tool, {size(t.dataSize)} data</span>{/if}</div>
  </div>
  <button class="ico" title={`Uninstall ${t.name}`} aria-label={`Uninstall ${t.name}`} onclick={() => (app.uninstall = { ...t, tool: true })}><Icon name="clean" /></button>
</article>
<style>
  article { background: var(--card); border-radius: 24px; padding: 18px 18px 18px 20px; display: flex; gap: 16px; align-items: center; min-width: 0; }
  h3 { font: 650 15px/1.35 var(--title); letter-spacing: -0.01em; }
  .face { width: 46px; height: 46px; border-radius: 14px; background: var(--oat); display: grid; place-items: center; flex: none; }
  .nums { display: flex; gap: 10px; align-items: baseline; margin-top: 6px; font-size: 12px; overflow: hidden; }
  .nums b { font-size: 14px; }
  .ico { padding: 10px; min-height: 0; border-radius: 50%; }
</style>
