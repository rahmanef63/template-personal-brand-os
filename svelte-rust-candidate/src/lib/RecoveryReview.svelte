<script>
  let { info, reviewed = $bindable(false) } = $props();
  const labels = { changed: 'Berubah', same: 'Sama', preserved: 'Tetap' };
  let summary = $derived(info.review);
  let tables = $derived([...summary.tables].sort((a, b) => {
    const rank = { changed: 0, preserved: 1, same: 2 };
    return rank[a.effect] - rank[b.effect];
  }));
</script>

<section class="review" data-review aria-label="Dampak pemulihan">
  <div class="name"><span>Tenant tujuan</span> <strong>{summary.tenant}</strong></div>
  <p><b>{summary.changed} dari {tables.length} tabel berubah.</b>
    {#if summary.preserved}
      {summary.preserved} tabel di luar v1 tetap tersimpan.
    {/if}
  </p>
  {#if info.legacy}
    <p class="warning">Cadangan v1 tidak memuat nama tenant. Periksa asal berkas sebelum mengganti data.</p>
  {:else if summary.unmarkedV2}
    <p class="warning">Arsip v2 lama ini tidak mencantumkan tenant. Cocokkan dengan salinan sumber.</p>
  {:else}
    <p class="confirmed">Penanda tenant cocok.</p>
  {/if}
  {#if info.legacy || summary.unmarkedV2}
    <label class="origin"><input type="checkbox" bind:checked={reviewed} />
      <span>Saya sudah memeriksa asal arsip untuk tenant {summary.tenant}.</span>
    </label>
  {/if}
  <details>
    <summary>Bandingkan isi per tabel</summary>
    <table>
      <caption>Jumlah baris sebelum dan sesudah impor</caption>
      <thead><tr><th scope="col">Tabel</th><th scope="col">Kini</th><th scope="col">Baru</th></tr></thead>
      <tbody>
        {#each tables as t (t.name)}
          <tr class:changed={t.effect === 'changed'}>
            <th scope="row">{t.name}<small>{labels[t.effect]}</small></th><td>{t.before}</td><td>{t.after}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="foot">Tanda Berubah juga mencakup perubahan isi atau urutan baris ketika jumlahnya sama.</p>
  </details>
</section>

<style>
  .review {display:block; margin:1rem 0; border:1px solid #aabbaf; border-radius:12px; background:#f2f7f1; color:#19382e; padding:clamp(.65rem,2vw,1rem); text-align:left; font:400 .94rem/1.52 system-ui,sans-serif; overflow-wrap:anywhere}
  .name {display:flex; align-items:center; justify-content:space-between; flex-wrap:wrap; gap:.3rem .7rem; font-weight:600}
  .name strong {background:#214e40; padding:.15rem .62rem; color:#fff; border-radius:12px}
  p {margin:.5rem 0}
  .warning {border-left:3px solid #935e17; padding:.4rem .6rem; color:#623b08; background:#fff4d9}
  .origin {display:flex; align-items:start; gap:.5rem; padding:.5rem 0; cursor:pointer; line-height:1.5}
  .origin input[type="checkbox"] {flex:0 0 22px; width:22px; height:22px; min-height:22px; margin:0; accent-color:#214e40}
  .review details {position:static; border-top:1px solid #adbcac; margin-top:.7rem; background:transparent}
  .review summary {display:list-item; min-height:44px; padding:.65rem .1rem .2rem; cursor:pointer; font-weight:700; line-height:1.5; color:#144537; background:none; border:0}
  summary:focus-visible,input:focus-visible {outline:3px solid #0a58ac;outline-offset:3px}
  table {border-collapse:collapse; width:100%; table-layout:fixed; font-size:.88rem; font-variant-numeric:tabular-nums}
  caption,.foot {text-align:left; font-size:.82rem; color:#344b40}
  th,td {padding:.42rem .2rem; text-align:right; border-bottom:1px solid #c2d1c3; vertical-align:top}
  th:first-child {width:56%; font-weight:600; text-align:left}
  .changed {background:#d9ead7}
  small {display:block; font-weight:400; font-size:.8rem}
  .confirmed{color:#285c47}
</style>
