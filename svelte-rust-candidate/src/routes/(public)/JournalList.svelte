<script>
  import Arrow from './Arrow.svelte';
  import { dateLabel } from './studio.js';
  let { posts, heading = 'h3' } = $props();
</script>

<div class="journal-list">
  {#each posts as post (post.slug)}
    <article class="journal-entry">
      <div class="journal-meta">
        {#if post.tag}<span class="studio-kicker">{post.tag}</span>{/if}
        {#if dateLabel(post.publishedAt)}<time datetime={new Date(post.publishedAt).toISOString()}>
            {dateLabel(post.publishedAt)}
          </time>{/if}
      </div>
      <div class="journal-copy">
        {#if heading === 'h2'}
          <h2><a href={'/blog/' + encodeURIComponent(post.slug)}>{post.title}</a></h2>
        {:else}
          <h3><a href={'/blog/' + encodeURIComponent(post.slug)}>{post.title}</a></h3>
        {/if}
        {#if post.excerpt}<p>{post.excerpt}</p>{/if}
      </div>
      <span class="journal-arrow" aria-hidden="true"><Arrow direction="diagonal" /></span>
    </article>
  {/each}
</div>
