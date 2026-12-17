<script lang="ts">
  import { t } from "$lib/i18n";
  // Jednoduché modální okno. Escape nebo klik mimo okno ho zavře.
  import type { Snippet } from "svelte";

  let {
    title,
    onclose,
    children,
    footer,
    wide = false,
  }: { title: string; onclose: () => void; children: Snippet; footer?: Snippet; wide?: boolean } =
    $props();
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && onclose()} />

<div class="backdrop" role="presentation" onmousedown={(e) => e.target === e.currentTarget && onclose()}>
  <div class="modal" class:wide role="dialog" aria-modal="true" aria-label={title}>
    <header><h2>{title}</h2><button class="close" onclick={onclose} aria-label={t().common.close}>✕</button></header>
    <div class="body">{@render children()}</div>
    {#if footer}<footer>{@render footer()}</footer>{/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: 20; display: grid; place-items: center;
    background: rgb(0 0 0 / 0.35);
  }
  .modal {
    width: min(34rem, 94vw); max-height: 90vh; display: flex; flex-direction: column;
    background: var(--panel); border: 1px solid var(--border); border-radius: 0.7rem;
    box-shadow: 0 1rem 3rem rgb(0 0 0 / 0.25);
  }
  .modal.wide { width: min(52rem, 96vw); }
  header { display: flex; align-items: center; padding: 0.75rem 1rem; border-bottom: 1px solid var(--border); }
  h2 { margin: 0; font-size: 1.05rem; flex: 1; }
  .close { border: none; background: transparent; font-size: 1rem; }
  .body { padding: 1rem; overflow-y: auto; }
  footer {
    display: flex; gap: 0.5rem; justify-content: flex-end; padding: 0.75rem 1rem;
    border-top: 1px solid var(--border);
  }
</style>
