<script lang="ts">
  // Prameny na kartě osoby: název pramene, strana a odkaz na snímek nebo pramen.
  import { openUrl } from "@tauri-apps/plugin-opener";
  import type { Citation } from "$lib/types";
  import { safeUrl, sourceById, sourceLabel } from "./state.svelte";
  import CitationImage from "./CitationImage.svelte";
  import { tx } from "./texts";

  let { citations, onerror }: { citations: Citation[]; onerror: (m: string) => void } = $props();

  function open(url: string | null) {
    if (url) openUrl(url).catch((e) => onerror(String(e)));
  }
</script>

{#each citations as c, i (i)}
  {@const s = sourceById(c.source)}
  {@const url = safeUrl(c.url) ?? safeUrl(s?.url ?? "")}
  <span class="citation" class:with-image={c.media != null} title={[s?.author, s?.note, c.note].filter(Boolean).join("\n")}>
    {#if c.media != null}<CitationImage media={c.media} {onerror} />{/if}
    📜 {sourceLabel(s)}{#if c.page}, {c.page}{/if}
    {#if url}<button class="link" title={tx().openLink} onclick={() => open(url)}>↗</button>{/if}
  </span>
{/each}

<style>
  .citation { display: block; font-size: 0.85rem; color: var(--muted); }
  .citation.with-image { margin: 0.2rem 0; }
  .link { border: none; background: transparent; color: var(--accent); padding: 0 0.2rem; font-size: 0.85rem; }
</style>
