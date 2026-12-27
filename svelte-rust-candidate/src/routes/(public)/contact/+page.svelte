<script>
  import { onMount } from 'svelte';
  import Arrow from '../Arrow.svelte';

  let { data } = $props();
  let ready = $state(false);
  let forms = $state({
    contact: { busy: false, error: false, note: '' },
    newsletter: { busy: false, error: false, note: '' },
  });
  onMount(() => {
    ready = true;
  });

  /** @param {SubmitEvent} event @param {'contact' | 'newsletter'} kind */
  async function submit(event, kind) {
    event.preventDefault();
    const form = event.currentTarget;
    if (!(form instanceof HTMLFormElement) || forms[kind].busy) return;
    const entries = new FormData(form);
    const keys = kind === 'contact' ? ['name', 'email', 'topic', 'message'] : ['email'];
    const body = Object.fromEntries(
      keys.map((key) => [key, String(entries.get(key) || '').trim()]),
    );
    forms[kind] = { busy: true, error: false, note: 'Mengirim…' };
    try {
      const response = await fetch('/api/' + kind, {
        method: 'POST',
        headers: { 'content-type': 'application/json', accept: 'application/json' },
        body: JSON.stringify(body),
      });
      const result = await response.json();
      if (!response.ok || result.ok !== true) {
        forms[kind] = {
          busy: false,
          error: true,
          note:
            typeof result.error === 'string'
              ? result.error
              : 'Kiriman belum tersimpan. Periksa isian dan coba lagi.',
        };
        return;
      }
      form.reset();
      forms[kind] = {
        busy: false,
        error: false,
        note:
          kind === 'contact'
            ? 'Pesanmu tersimpan di demo lokal.'
            : 'Alamat email tersimpan di daftar jurnal demo lokal.',
      };
    } catch {
      forms[kind] = {
        busy: false,
        error: true,
        note: 'Belum mendapat konfirmasi dari studio. Periksa koneksi sebelum mencoba lagi.',
      };
    }
  }
</script>

<svelte:head>
  <title>Kontak — {data.site.siteName}</title>
  <meta
    name="description"
    content={'Hubungi ' +
      data.site.ownerName +
      ' untuk membahas proyek atau meminta bahan kerja studio.'}
  />
</svelte:head>

<div class="studio-wrap inner-page">
  <header class="page-heading">
    <h1>Mari <em>berbincang.</em></h1>
    <p>
      Ceritakan proyekmu atau sebutkan bahan kerja yang ingin kamu minta. Demo ini menyimpan kiriman
      di backend lokal.
    </p>
  </header>
  <noscript><p class="studio-empty">Aktifkan JavaScript untuk mengirim formulir.</p></noscript>
  <div class="contact-grid">
    <section class="contact-section" aria-labelledby="contact-title">
      <h2 id="contact-title">Kirim pesan</h2>
      <form method="post" action="/api/contact" onsubmit={(event) => submit(event, 'contact')}>
        <fieldset disabled={!ready || forms.contact.busy}>
          <legend class="studio-sr">Rincian kontak dan pesan</legend>
          <div class="form-pair">
            <label>
              Nama<input name="name" type="text" autocomplete="name" required maxlength="100" />
            </label>
            <label>
              Email<input name="email" type="email" autocomplete="email" required maxlength="254" />
            </label>
          </div>
          <label>
            Topik<input name="topic" type="text" required maxlength="120" value={data.topic} />
          </label>
          <label>
            Pesan<textarea name="message" rows="5" required maxlength="3000"></textarea>
          </label>
          <button class="studio-button" type="submit">Kirim pesan <Arrow /></button>
        </fieldset>
        <p
          class="form-note"
          class:form-error={forms.contact.error}
          role="status"
          aria-live="polite"
        >
          {forms.contact.note}
        </p>
      </form>
    </section>
    <aside class="newsletter-box" aria-labelledby="newsletter-title">
      <svg
        class="envelope"
        viewBox="0 0 92 63"
        width="78"
        height="54"
        fill="none"
        aria-hidden="true"
      >
        <g transform="rotate(-7 46 32)">
          <path d="M8 8h74v46H8z" fill="#eee7d4" stroke="currentColor" stroke-width="1.6" /><path
            d="m8 9 37 28L82 9M9 53l25-24m48 24L57 29"
            stroke="currentColor"
            stroke-width="1.6"
          /><path d="M62 15h12v10H62z" fill="#d15c40" />
        </g>
      </svg>
      <h2 id="newsletter-title">Daftar jurnal</h2>
      <p>Simpan alamat emailmu di daftar pembaca catatan studio.</p>
      <form
        method="post"
        action="/api/newsletter"
        onsubmit={(event) => submit(event, 'newsletter')}
      >
        <fieldset disabled={!ready || forms.newsletter.busy}>
          <legend class="studio-sr">Pendaftaran pembaca</legend>
          <label>
            Email<input name="email" type="email" autocomplete="email" required maxlength="254" />
          </label>
          <button class="studio-text-link" type="submit">Daftarkan email <Arrow /></button>
        </fieldset>
        <p
          class="form-note"
          class:form-error={forms.newsletter.error}
          role="status"
          aria-live="polite"
        >
          {forms.newsletter.note}
        </p>
      </form>
    </aside>
  </div>
</div>
