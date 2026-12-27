<script>
  import { canvasSource } from '../../../lib/composition.js';
  import Artwork from '../Artwork.svelte';
  import Arrow from '../Arrow.svelte';
  let { data } = $props();
</script>

<svelte:head>
  <title>Tentang — {data.site.siteName}</title>
  <meta
    name="description"
    content={'Tentang ' +
      data.site.ownerName +
      ', ' +
      data.site.ownerRole.toLowerCase() +
      '. ' +
      data.site.tagline}
  />
</svelte:head>

<div class="studio-wrap inner-page">
  <header class="page-heading">
    <p class="studio-kicker"><span class="short-rule"></span> Tentang</p>
    <h1>Saya <em>{data.site.ownerName}.</em></h1>
    <p>{data.site.ownerRole}. {data.site.tagline}</p>
  </header>
  <div class="about-grid">
    {#if canvasSource(data.site.profileImageUrl)}
      <img
        style="display:block;width:100%;height:auto"
        src={canvasSource(data.site.profileImageUrl)}
        alt={'Profil ' + data.site.ownerName}
      />
    {:else}
      <div
        class="about-art"
        role="img"
        aria-label="Komposisi kartu cetak dengan monogram desainer."
      >
        <Artwork kind="identity" mark={data.site.ownerInitials || 'AS'} />
      </div>
    {/if}
    <section class="about-copy">
      <h2>Dimulai dari <em>percakapan.</em></h2>
      <p>
        Sebelum memilih warna atau menggambar bentuk, saya ingin tahu bagaimana orang menyebut,
        memakai, dan mengingat sebuah bisnis.
      </p>
      <p>
        Dari percakapan itu, saya menyusun bahasa visual yang bisa digunakan dalam keseharian.
        Bentuknya bisa berupa identitas, halaman editorial, atau kemasan yang sampai ke tangan
        pelanggan.
      </p>
      <a class="studio-text-link" href="/portfolio">Jelajahi karya <Arrow /></a>
    </section>
  </div>
</div>
