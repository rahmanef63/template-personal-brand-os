<script>
  import Arrow from '../../Arrow.svelte';
  import { dateLabel, localImagePath } from '../../studio.js';
  let { data } = $props();
  let post = $derived(data.post);
  let cover = $derived(localImagePath(post.cover));
  let blocks = $derived(
    (post.body || '')
      .split(/\r?\n\s*\r?\n/)
      .map((block) => block.trim())
      .filter(Boolean),
  );
</script>

<svelte:head>
  <title>{post.title} — {data.site.siteName}</title>
  <meta
    name="description"
    content={post.excerpt || 'Catatan studio ' + data.site.ownerName + '.'}
  />
</svelte:head>

<article class="studio-wrap inner-page reading-page">
  <a class="studio-back" href="/blog"><Arrow direction="left" /> Kembali ke jurnal</a>
  <header class="page-heading reading-heading">
    {#if post.tag}<p class="studio-kicker"><span class="short-rule"></span> {post.tag}</p>{/if}
    <h1>{post.title}</h1>
    {#if post.excerpt}<p class="reading-deck">{post.excerpt}</p>{/if}
    <div class="byline">
      {#if post.author}<span>{post.author}</span>{/if}
      {#if dateLabel(post.publishedAt)}<time datetime={new Date(post.publishedAt).toISOString()}>
          {dateLabel(post.publishedAt)}
        </time>{/if}
      {#if Number(post.readMin) > 0}<span>{post.readMin} menit baca</span>{/if}
    </div>
  </header>
  {#if cover}
    <img class="reading-cover" src={cover} alt={post.title} />
  {/if}
  <div class="reading-body">
    {#each blocks as block}
      {#if /^#{1,3}\s+[^\n]+$/.test(block)}
        <h2>{block.replace(/^#{1,3}\s+/, '')}</h2>
      {:else if block.split(/\r?\n/).every((line) => /^[-*]\s+/.test(line))}
        <ul>
          {#each block.split(/\r?\n/) as line}<li>{line.replace(/^[-*]\s+/, '')}</li>{/each}
        </ul>
      {:else}
        <p>{block}</p>
      {/if}
    {/each}
    <a class="studio-text-link" href="/blog">Kembali ke semua tulisan <Arrow /></a>
  </div>
</article>
