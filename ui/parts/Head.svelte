<script>
  let { title, children } = $props()
</script>
<div class="head"><h1>{title}</h1><p>{@render children?.()}</p></div>
