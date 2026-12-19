<script lang="ts">
  // Náhled obrázku u citace (výřez z matriky, rodný list …). Kliknutím se obrázek zvětší,
  // jiný soubor než obrázek (třeba PDF) se otevře v jiném programu.
  import Modal from "$lib/Modal.svelte";
  import { t } from "$lib/i18n";
  import { api, errorText, imageUrl } from "../media/api";
  import { tx } from "./texts";

  let {
    media,
    onerror,
    onremove,
  }: {
    media: number;
    onerror: (message: string) => void;
    /** Odebrat obrázek od citace (jen ve formuláři). */
    onremove?: () => void;
  } = $props();

  let failed = $state(false);
  let open = $state(false);
  $effect(() => {
    void media;
    failed = false;
  });

  async function openExternally() {
    try {
      await api.open(media);
    } catch (e) {
      onerror(errorText(e));
    }
  }
</script>

<button
  type="button"
  class="thumb"
  title={tx().imageTitle}
  onclick={() => (failed ? openExternally() : (open = true))}
>
  {#if failed}<span aria-hidden="true">📄</span>{:else}<img src={imageUrl(media)} alt={tx().imageAlt} onerror={() => (failed = true)} />{/if}
</button>

{#if open}
  <Modal title={tx().imageAlt} onclose={() => (open = false)} wide>
    <img class="full" src={imageUrl(media)} alt={tx().imageAlt} />
    {#snippet footer()}
      {#if onremove}
        <button
          class="danger"
          onclick={() => {
            open = false;
            onremove?.();
          }}>{tx().imageRemove}</button
        >
      {/if}
      <span style="flex: 1"></span>
      <button onclick={openExternally}>{tx().imageOpen}</button>
      <button class="primary" onclick={() => (open = false)}>{t().common.close}</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .thumb {
    width: 2.6rem; height: 2rem; padding: 0; overflow: hidden; flex: none; cursor: zoom-in;
    border: 1px solid var(--border); border-radius: 0.3rem; background: var(--panel-2);
    display: inline-grid; place-items: center; vertical-align: middle;
  }
  .thumb img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .full { display: block; max-width: 100%; max-height: 70vh; margin: 0 auto; object-fit: contain; }
  .danger { color: var(--danger); }
</style>
