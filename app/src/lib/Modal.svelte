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
    background: var(--backdrop);
  }
  .modal {
    width: min(34rem, 94vw); max-height: 90vh; display: flex; flex-direction: column;
    background: var(--panel); border: 1px solid var(--border); border-radius: calc(var(--radius-lg) + 2px);
    box-shadow: var(--shadow-lg);
  }
  .modal.wide { width: min(52rem, 96vw); }
  header { display: flex; align-items: center; padding: 0.9rem 1.1rem 0.7rem; border-bottom: 1px solid var(--border); }
  h2 { margin: 0; font-size: 1.1rem; flex: 1; font-family: var(--font-name); }
  .close { border: none; background: transparent; font-size: 1rem; color: var(--muted); }
  .body { padding: 1rem; overflow-y: auto; }
  footer {
    display: flex; gap: 0.5rem; justify-content: flex-end; padding: 0.75rem 1.1rem;
    border-top: 1px solid var(--border); background: var(--panel-2);
    border-radius: 0 0 calc(var(--radius-lg) + 1px) calc(var(--radius-lg) + 1px);
  }
</style>
