<script>
  let { title, revision, busy, onrestore } = $props();
  const id = $props.id();
  let dialog = $state();

  export function show(trigger) {
    // Native close returns focus to the trigger even after a touch activation.
    trigger.focus({ preventScroll: true });
    dialog.showModal();
  }

  export function isOpen() {
    return dialog?.open;
  }

  async function restore() {
    if (busy || !dialog.open) return;
    dialog.close();
    await onrestore();
  }
</script>

<dialog
  class="recovery"
  bind:this={dialog}
  aria-labelledby="{id}-title"
  aria-describedby="{id}-detail"
>
  <h2 id="{id}-title">Pulihkan versi sebelumnya?</h2>
  <p id="{id}-detail">
    Isi lokal <strong>{title}</strong> pada revisi {revision} akan diganti dengan versi sebelum
    impor terakhir. Titik pemulihan ini hanya dapat digunakan sekali.
  </p>
  <div class="choices">
    <button type="button" onclick={() => dialog.close()}>Batal</button>
    <button type="button" class="restore" disabled={busy} onclick={restore}>Ya, pulihkan</button>
  </div>
</dialog>

<style>
  .recovery {
    box-sizing: border-box;
    width: min(92vw, 27rem);
    overflow-wrap: anywhere;
    max-width: none;
    max-height: 88dvh;
    overflow: auto;
    overscroll-behavior: contain;
    padding: clamp(14px, 4vw, 24px);
    border: 1px solid #a6aba5;
    border-radius: 12px;
    background: white;
    color: #1c201e;
    font-size: 1rem;
  }
  .recovery::backdrop {
    background: #142a23b9;
  }
  .recovery h2 {
    margin: 0;
    font-size: 1.3rem;
  }
  .choices {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
  }
  .recovery button {
    color: #1c201e;
    border: 1px solid transparent;
    border-radius: 24px;
    min-height: 44px;
    cursor: pointer;
    font: 600 1rem/1.3 system-ui;
    flex: 1 1 8rem;
    min-width: 0;
    justify-content: center;
    padding: 0.5rem 0.9rem;
    overflow-wrap: anywhere;
    background: #ecece8;
  }
  .recovery button.restore {
    color: white;
    background: #8b3020;
  }
</style>
