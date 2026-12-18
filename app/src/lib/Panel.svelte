<script lang="ts">
  import { t } from "$lib/i18n";
  // Přehled v levém sloupci místo seznamu osob (hledání, kontrola, výročí, duplicity).
  // Na rozdíl od okna (Modal) nezakrývá kartu: klik na osobu ukáže její kartu vpravo
  // a přehled i s výsledky zůstane. Křížek nebo Esc vrátí seznam osob.
  // Má stejné vlastnosti jako Modal, takže funkce mezi nimi jen vymění import.
  import type { Snippet } from "svelte";

  let {
    title,
    onclose,
    children,
    footer,
  }: {
    title: string;
    onclose: () => void;
    children: Snippet;
    footer?: Snippet;
    /** Jen kvůli shodě s Modal (šířku určuje sloupec). */
    wide?: boolean;
  } = $props();

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented) return;
    e.preventDefault();
    onclose();
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="panel" aria-label={title} data-panel {onkeydown}>
  <header>
    <h2>{title}</h2>
    <button class="close" onclick={onclose} aria-label={t().common.close} title={t().common.close}>✕</button>
  </header>
  <div class="body">{@render children()}</div>
  {#if footer}<footer>{@render footer()}</footer>{/if}
</section>

<style>
  .panel { display: flex; flex-direction: column; flex: 1; min-height: 0; }
  header { display: flex; align-items: center; padding: 0.55rem 0.6rem 0.45rem 0.85rem; border-bottom: 1px solid var(--border); }
  h2 { margin: 0; font-size: 1rem; flex: 1; font-family: var(--font-name); }
  .close { border: none; background: transparent; font-size: 1rem; color: var(--muted); }
  .body { padding: 0.75rem; overflow-y: auto; flex: 1; min-height: 0; }
  footer {
    display: flex; gap: 0.5rem; justify-content: flex-end; flex-wrap: wrap; padding: 0.55rem 0.75rem;
    border-top: 1px solid var(--border); background: var(--panel-2);
  }
</style>
