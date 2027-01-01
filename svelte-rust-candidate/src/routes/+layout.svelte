<script>
  import { page } from '$app/state';
  let { children, data } = $props();
  let internal = $derived(
    /^\/(setup|admin|dashboard)(\/|$)/.test(page.url.pathname) || page.status !== 200,
  );
  let canonical = $derived(data.origin + page.url.pathname);
  const softwareSchemaHtml = '<scr' + 'ipt type="application/ld+json">' + "{\"@context\":\"https://schema.org\",\"@type\":\"SoftwareApplication\",\"name\":\"Personal Brand OS\",\"description\":\"Headless personal-brand website operating system template by Rahman Fakhru.\",\"url\":\"https://os-personal-branding.rahmanef.com/\",\"applicationCategory\":\"BusinessApplication\",\"operatingSystem\":\"Web\",\"isAccessibleForFree\":true,\"author\":{\"@type\":\"Person\",\"name\":\"Rahman Fakhru\",\"url\":\"https://rahmanef.com\"}}" + '</scr' + 'ipt>';
</script>

<svelte:head>
  {#if internal}<meta name="robots" content="noindex, nofollow" />
  {:else}<link rel="canonical" href={canonical} /><meta
      property="og:type"
      content="website"
    /><meta
      property="og:site_name"
      content="Personal Brand OS"
    /><meta
      property="og:title"
      content="Personal Brand OS"
    /><meta
      property="og:description"
      content="Headless personal-brand website operating system template by Rahman Fakhru."
    /><meta
      property="og:url"
      content={canonical}
    /><meta property="og:locale" content="id_ID" /><meta
      name="twitter:card"
      content="summary_large_image"
    /><meta
      name="twitter:title"
      content="Personal Brand OS"
    /><meta
      name="twitter:description"
      content="Headless personal-brand website operating system template by Rahman Fakhru."
    />{@html softwareSchemaHtml}{/if}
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
