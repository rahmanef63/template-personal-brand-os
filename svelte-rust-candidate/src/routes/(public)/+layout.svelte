<script>
  import { canvasSource } from '../../lib/composition.js';
  import { afterNavigate } from '$app/navigation';
  import { page } from '$app/state';
  import Arrow from './Arrow.svelte';
  import './public.css';

  let { data, children } = $props();
  const links = [
    { href: '/portfolio', label: 'Karya' },
    { href: '/about', label: 'Tentang' },
    { href: '/services', label: 'Layanan' },
    { href: '/blog', label: 'Jurnal' },
    { href: '/resources', label: 'Pustaka' },
  ];
  let menu = $state();
  let menuSummary = $state();
  let pathname = $derived(page.url.pathname);
  let brand = $derived(
    /^#[\da-f]{6}$/i.test(data.site.brandColor || '') ? data.site.brandColor : '#b43c24',
  );

  afterNavigate(() => {
    if (menu) menu.open = false;
  });

  function current(href) {
    if (pathname === href || pathname === href + '/') return 'page';
    if (pathname.startsWith(href + '/')) return 'location';
    return undefined;
  }

  function onKey(event) {
    if (event.key === 'Escape' && menu?.open) {
      menu.open = false;
      menuSummary?.focus();
    }
  }
</script>

<svelte:head>
  {#if canvasSource(data.site.faviconUrl)}<link
      rel="icon"
      href={canvasSource(data.site.faviconUrl)}
    />{/if}
</svelte:head>
<svelte:window onkeydown={onKey} />
<div
  class="public-shell"
  lang="id"
  data-theme={data.site.themeDefault || 'light'}
  style:--brand={brand}
>
  <a class="studio-skip" href="#studio-main">Langsung ke isi</a>
  <header class="studio-header">
    <div class="studio-wrap header-row">
      <a href="/os/personal-brand-os" class="studio-wordmark">
        {#if canvasSource(data.site.logoUrl)}
          <img
            width="42"
            height="42"
            style="object-fit:contain"
            src={canvasSource(data.site.logoUrl)}
            alt=""
          />
        {:else}<span
            class="brand-symbol"
            aria-hidden="true"
            data-text={data.site.ownerInitials || 'AS'}
          ></span>{/if}
        <span>
          {data.site.siteName || data.site.ownerName}<span class="studio-sr"> · Beranda</span>
        </span>
      </a>
      <nav class="desktop-menu" aria-label="Navigasi utama">
        {#each links as link (link.href)}
          <a href={link.href} aria-current={current(link.href)}>{link.label}</a>
        {/each}
        <a href="/contact" class="header-contact" aria-current={current('/contact')}>
          Kontak <Arrow direction="diagonal" />
        </a>
      </nav>
      <details class="mobile-menu" bind:this={menu}>
        <summary bind:this={menuSummary}>
          Menu <span class="menu-lines" aria-hidden="true"></span>
        </summary>
        <nav aria-label="Navigasi utama seluler">
          {#each links as link (link.href)}
            <a href={link.href} aria-current={current(link.href)}>
              {link.label}<Arrow direction="diagonal" />
            </a>
          {/each}
          <a href="/contact" aria-current={current('/contact')}>
            Kontak<Arrow direction="diagonal" />
          </a>
        </nav>
      </details>
    </div>
  </header>

  <main id="studio-main" tabindex="-1">
    {@render children()}
  </main>

  <footer class="studio-footer">
    <div class="studio-wrap">
      {#if !current('/contact')}
        <div class="footer-invitation">
          <p>Punya proyek <em>desain?</em></p>
          <a class="studio-button button-light" href="/contact">
            Ceritakan idemu <Arrow direction="diagonal" />
          </a>
        </div>
      {/if}
      <div class="footer-row">
        <div>
          <a class="footer-name" href="/os/personal-brand-os">{data.site.ownerName}</a>
          <p>{data.site.ownerRole}</p>
        </div>
        <nav aria-label="Administrasi situs">
          <a href="/catalog">Katalog</a>
          {#if current('/os/personal-brand-os')}
            <a
              href={'/os/personal-brand-os?variant=' +
                (page.url.searchParams.get('variant') === 'b' ? 'a' : 'b')}
            >
              Tampilan {page.url.searchParams.get('variant') === 'b' ? 'A' : 'B'}
            </a>
          {/if}
          <a href="/setup">Panduan setup</a>
          <a href="/admin">Admin demo</a>
        </nav>
      </div>
    </div>
  </footer>
</div>
