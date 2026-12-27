<script>
  let { direction = 'right' } = $props();
</script>

<svg
  class="studio-arrow"
  width="20"
  height="20"
  viewBox="0 0 24 24"
  fill="none"
  aria-hidden="true"
  focusable="false"
>
  {#if direction === 'diagonal'}
    <path d="M5 19 19 5M6 5h13v13" />
  {:else if direction === 'left'}
    <path d="M20 12H4m7-7-7 7 7 7" />
  {:else}
    <path d="M4 12h16m-7-7 7 7-7 7" />
  {/if}
</svg>
