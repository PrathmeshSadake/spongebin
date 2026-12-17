<script>
  // A checkbox that can also show "some of these".
  let { checked, some = false, label, onchange, disabled = false } = $props()
  let el
  $effect(() => { el.indeterminate = some && !checked })
</script>
<input type="checkbox" bind:this={el} {checked} {disabled} aria-label={label} onchange={(e) => onchange(e.currentTarget.checked)} onclick={(e) => e.stopPropagation()} />
