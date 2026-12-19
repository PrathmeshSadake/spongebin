<script>
  // Stands in for a list while it loads.
  let { rows = 6, text = 'Loading…' } = $props()
</script>
<div class="panel" role="status"><div class="row"><span class="spin"></span><span class="muted">{text}</span></div>
  {#each Array(rows) as _, i}<div class="row"><span class="bone" style:width="17px" style:height="17px"></span><span class="grow"><span class="bone" style:width="{58 - ((i * 13) % 34)}%"></span></span><span class="bone" style:width="62px"></span></div>{/each}</div>
