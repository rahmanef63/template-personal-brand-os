<script>
  import Workspace from '../../../../lib/Workspace.svelte';
  let { data } = $props();
</script>

<svelte:head>
  <title
    >{data.item?.title || data.content.title || data.content.studio?.siteName || data.entry.title} · {data
      .entry.title}</title
  >
  <meta
    name="description"
    content={data.item?.summary || data.content.intro || data.entry.summary}
  />
</svelte:head>
{#key data.entry.slug}
  <Workspace {data} />
{/key}
