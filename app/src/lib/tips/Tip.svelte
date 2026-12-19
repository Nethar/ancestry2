<script lang="ts">
  // Bublina „Tip“ u místa, kterého se týká. Ukáže se jen poprvé; po „Rozumím“ už ne.
  import { t } from "$lib/i18n";
  import { dismissTip, tipVisible } from "./tips.svelte";

  let {
    id,
    text,
    style = "",
    arrow = "none",
  }: {
    /** Klíč tipu (pamatuje se, že už byl zavřený). */
    id: string;
    text: string;
    /** Umístění (position: absolute) v rodiči, např. "right: 0.75rem; bottom: 3.5rem". */
    style?: string;
    /** Na kterou stranu ukazuje šipka bubliny. */
    arrow?: "down-right" | "none";
  } = $props();
</script>

{#if tipVisible(id)}
  <div class="tip" class:arrow-down-right={arrow === "down-right"} {style} role="note" data-tip={id}>
    <span class="label">{t().common.tip}</span>
    <p>{text}</p>
    <button class="primary" onclick={() => dismissTip(id)}>{t().common.gotIt}</button>
  </div>
{/if}

<style>
  .tip {
    position: absolute; z-index: 6; max-width: 22rem;
    padding: 0.6rem 0.75rem; border-radius: var(--radius);
    background: var(--panel); border: 1px solid var(--accent); box-shadow: var(--shadow);
    font-size: 0.85rem;
  }
  .label {
    display: inline-block; margin-bottom: 0.25rem; padding: 0 0.4rem; border-radius: var(--radius);
    background: var(--accent); color: var(--accent-ink); font-size: 0.75rem; font-weight: 600;
  }
  p { margin: 0 0 0.5rem; line-height: 1.4; }
  button { float: right; padding: 0.15rem 0.7rem; font-size: 0.85rem; }
  .arrow-down-right::after {
    content: ""; position: absolute; right: 1.1rem; bottom: -6px; width: 10px; height: 10px;
    background: var(--panel); border-right: 1px solid var(--accent); border-bottom: 1px solid var(--accent);
    transform: rotate(45deg);
  }
</style>
