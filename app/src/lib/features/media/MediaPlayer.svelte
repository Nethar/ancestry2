<script lang="ts">
  // Přehrávač zvuku nebo videa vloženého do rodokmenu. Soubor se načte celý a přehrává
  // se z paměti: přehrávače v okně programu (hlavně WebKit) neumí spolehlivě číst média
  // po částech z vlastní adresy media://.
  import { tx } from "./texts";

  let { url, video = false, onerror }: { url: string; video?: boolean; onerror: () => void } = $props();

  let src = $state<string | null>(null);

  $effect(() => {
    let objectUrl: string | null = null;
    let cancelled = false;
    src = null;
    fetch(url)
      .then((r) => (r.ok ? r.blob() : Promise.reject(new Error(String(r.status)))))
      .then((blob) => {
        if (cancelled) return;
        objectUrl = URL.createObjectURL(blob);
        src = objectUrl;
      })
      .catch(() => !cancelled && onerror());
    return () => {
      cancelled = true;
      if (objectUrl) URL.revokeObjectURL(objectUrl);
    };
  });
</script>

{#if video}
  {#if src}
    <!-- svelte-ignore a11y_media_has_caption -->
    <video class="player video" controls preload="metadata" {src} onerror={onerror}></video>
  {:else}
    <div class="player audio"><span class="muted small">{tx().loading}</span></div>
  {/if}
{:else}
  <div class="player audio">
    <span class="note" aria-hidden="true">🔊</span>
    {#if src}
      <audio controls preload="metadata" {src} onerror={onerror}></audio>
    {:else}
      <span class="muted small">{tx().loading}</span>
    {/if}
  </div>
{/if}

<style>
  .player { width: 100%; border-radius: 0.4rem; }
  .player.video { max-height: 22rem; background: #000; display: block; }
  .player.audio {
    height: 10rem; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 0.8rem;
    background: #0001; padding: 0 1rem; box-sizing: border-box;
  }
  .note { font-size: 2.5rem; }
  audio { width: 100%; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
</style>
