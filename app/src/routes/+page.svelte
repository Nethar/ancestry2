<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  type AppInfo = { app_version: string; core_version: string; file_extension: string };
  let info = $state<AppInfo | null>(null);
  let error = $state("");

  onMount(async () => {
    try {
      info = await invoke<AppInfo>("app_info");
    } catch (e) {
      error = String(e);
    }
  });
</script>

<main>
  <h1>Ancestry 2</h1>
  <p>Program pro tvorbu a správu rodokmenů. Toto je kostra projektu.</p>
  {#if info}
    <p class="muted">Verze {info.app_version} · jádro {info.core_version} · soubory .{info.file_extension}</p>
  {:else if error}
    <p class="muted">Jádro není dostupné: {error}</p>
  {/if}
</main>

<style>
  :global(body) {
    margin: 0;
    font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
    color: #1f2328;
    background: #f6f7f9;
  }
  @media (prefers-color-scheme: dark) {
    :global(body) { color: #e6e6e6; background: #1b1d21; }
  }
  main { padding: 3rem; max-width: 48rem; margin: 0 auto; }
  h1 { font-weight: 600; margin-bottom: 0.25rem; }
  .muted { opacity: 0.65; font-size: 0.9rem; }
</style>
