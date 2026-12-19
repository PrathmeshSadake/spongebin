<script>
  // value = null means it's still being worked out.
  let { label, value, unit = '', note = '', children } = $props()
</script>
<section class="panel card">
  <h2>{label}</h2>
  {#if value == null}<div class="v"><span class="bone" style:width="55%" style:height="22px" style:margin="5px 0"></span></div>
  {:else}<div class="v">{value} {#if unit}<small>{unit}</small>{/if}</div>{/if}
  {@render children?.()}
  {#if note}<p class="note">{note}</p>{/if}
</section>
<style>
  .note { overflow: hidden; text-overflow: ellipsis; }
</style>
