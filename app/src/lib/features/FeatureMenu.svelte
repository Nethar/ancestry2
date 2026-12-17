<script lang="ts">
  // Tlačítko s nabídkou funkcí z registru (Import, Export, Nástroje).
  import ContextMenu from "$lib/ContextMenu.svelte";
  import { featuresIn } from "./registry";
  import type { Feature, FeatureMenu } from "./types";

  let {
    menu,
    label,
    hasTree,
    onopen,
  }: { menu: FeatureMenu; label: string; hasTree: boolean; onopen: (f: Feature) => void } = $props();

  const items = $derived(featuresIn(menu, hasTree));
  let at = $state<{ x: number; y: number } | null>(null);
</script>

{#if items.length}
  <button
    aria-haspopup="menu"
    onclick={(e) => {
      const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
      at = { x: r.left, y: r.bottom + 2 };
    }}>{label} ▾</button
  >
  {#if at}
    <ContextMenu
      x={at.x}
      y={at.y}
      items={items.map((f) => ({ label: f.label, action: () => onopen(f) }))}
      onclose={() => (at = null)}
    />
  {/if}
{/if}
