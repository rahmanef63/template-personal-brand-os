<script>
  import { page } from '$app/state';
  let { children, data } = $props();
  let internal = $derived(
    /^\/(setup|admin|dashboard)(\/|$)/.test(page.url.pathname) || page.status !== 200,
  );
  let canonical = $derived(data.origin + page.url.pathname);
</script>

<svelte:head>
  {#if internal}<meta name="robots" content="noindex, nofollow" />
  {:else}<link rel="canonical" href={canonical} /><meta
      property="og:url"
      content={canonical}
    /><meta property="og:locale" content="id_ID" />{/if}
</svelte:head>
{@render children()}

<style>
  :global(body) {
    margin: 0;
  }
  :global(*) {
    box-sizing: border-box;
  }
</style>
