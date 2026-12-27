<script>
  let { item } = $props();
</script>

<svg class="catalog-print" viewBox="0 0 260 190" aria-hidden="true" style:background={item.color}>
  <path d={item.path} fill="#20201f" fill-rule="evenodd" />
  <path d="M9 9h8M13 5v8m230 168h8m-4-4v8" stroke="#20201f" />
</svg>
