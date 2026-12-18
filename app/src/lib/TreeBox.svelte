<svelte:options namespace="svg" />

<script lang="ts">
  // Obsah boxu osoby ve stromu a v zobrazení: pruh podle pohlaví, portrét
  // a řádky podle šablony boxu. Rámeček a reakce na myš řeší rodič.
  import { mediaUrl } from "./labels";
  import { splitName, years, type NodeBox } from "./treeLayout";

  let {
    node,
    w,
    h,
    photo = "color",
    clipId,
  }: { node: NodeBox; w: number; h: number; photo?: "color" | "gray" | "none"; clipId: string } = $props();

  const portrait = $derived(photo !== "none" && node.person.portrait !== null);
  const lines = $derived.by(() => {
    // prázdné řádky se vynechají, zbytek je svisle uprostřed boxu
    if (node.lines) return node.lines.filter((l) => l.text);
    const [given, surname] = splitName(node.person.name, portrait);
    return [{ text: given }, { text: surname, bold: true }, { text: years(node.person) }];
  });
  const tx = $derived(portrait ? 58 : 14);
  /** Řádky svisle uprostřed boxu. */
  const top = $derived((h - (lines.length * 16 - 4)) / 2 + 9);
</script>

<g>
<rect width={w} height={h} rx="8" class="box" style:fill={node.color} style:stroke={node.border} />
<rect width="4" height={h - 16} x="0" y="8" class="bar" />
{#if portrait}
  <clipPath id={clipId}><circle cx="30" cy={h / 2} r="20" /></clipPath>
  <image
    href={mediaUrl(node.person.portrait!)}
    x="10"
    y={h / 2 - 20}
    width="40"
    height="40"
    clip-path="url(#{clipId})"
    preserveAspectRatio="xMidYMid slice"
    class:gray={photo === "gray"}
  />
{/if}
{#each lines as l, i}
  <text x={tx} y={top + i * 16} class:bold={l.bold} style:fill={node.ink} style:font-weight={node.bold ? 700 : undefined} style:font-style={node.italic ? "italic" : undefined}>{l.text}</text>
{/each}
<title>{node.person.name}{node.person.birth ? `\n* ${node.person.birth}` : ""}{node.person.death ? `\n† ${node.person.death}` : ""}</title>
</g>

<style>
  .box { fill: var(--panel); stroke: var(--border-strong); stroke-width: var(--line); filter: drop-shadow(var(--tree-shadow)); }
  :global(.node:hover) .box { stroke: var(--accent); }
  :global(.node.root) .box,
  :global(.node.selected) .box { stroke: var(--accent); stroke-width: 2.5; }
  .bar { fill: var(--unknown); }
  :global(.node.Male) .bar { fill: var(--male); }
  :global(.node.Female) .bar { fill: var(--female); }
  text { fill: var(--muted); font-size: 12px; }
  text.bold { fill: currentColor; font-weight: 600; font-size: 14px; font-family: var(--font-name); }
  :global(.node.colored) text { fill: #4b5058; }
  :global(.node.colored) text.bold { fill: #1d2025; }
  .gray { filter: grayscale(1); }
</style>
