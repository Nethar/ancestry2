<script lang="ts">
  // Import GEDCOM: soubor z jiného programu se otevře jako nový, zatím neuložený rodokmen.
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import Modal from "$lib/Modal.svelte";
  import type { TreeOverview, UiError } from "$lib/types";
  import type { FeatureProps } from "../types";

  let { app, onclose }: FeatureProps = $props();

  const saved = (() => {
    try {
      return JSON.parse(localStorage.getItem("gedcom-import") ?? "{}");
    } catch {
      return {};
    }
  })();
  let mediaAsLinks = $state<boolean>(saved.mediaAsLinks ?? false);
  let keepIds = $state<boolean>(saved.keepIds ?? true);
  let busy = $state(false);
  let failed = $state("");

  async function choose() {
    const path = await open({
      multiple: false,
      directory: false,
      filters: [
        { name: "GEDCOM", extensions: ["ged", "gdz", "gedcom", "zip"] },
        { name: "Všechny soubory", extensions: ["*"] },
      ],
    });
    if (typeof path !== "string" || !(await app.confirmDiscard())) return;
    localStorage.setItem("gedcom-import", JSON.stringify({ mediaAsLinks, keepIds }));
    busy = true;
    failed = "";
    try {
      const tree = await invoke<TreeOverview>("gedcom_import", {
        path,
        options: { media_as_links: mediaAsLinks, keep_ids: keepIds },
      });
      app.showTree(tree);
      const n = tree.report?.warnings.length ?? 0;
      app.notify(
        `Načteno ${tree.stats.people} osob. ${n ? `Upozornění: ${n} (v O rodokmenu). ` : ""}Uložte rodokmen tlačítkem Uložit.`,
      );
      onclose();
    } catch (e) {
      failed = (e as UiError).message ?? String(e);
    } finally {
      busy = false;
    }
  }
</script>

<Modal title="Import GEDCOM" {onclose}>
  <p class="small">
    Načte rodokmen z jiného programu ve formátu GEDCOM (verze 5.5, 5.5.1 i 7.0, také balíček GEDZIP s fotkami).
    Otevře se jako nový rodokmen; původní soubor zůstane beze změny.
  </p>
  <label><input type="checkbox" bind:checked={mediaAsLinks} /> fotky a soubory jen jako odkazy na soubory na disku</label>
  <label><input type="checkbox" bind:checked={keepIds} /> převzít identifikátory osob ze souboru</label>
  {#if failed}<p class="error-text">{failed}</p>{/if}
  {#snippet footer()}
    <button onclick={onclose}>Zrušit</button>
    <button class="primary" onclick={choose} disabled={busy}>{busy ? "Načítám…" : "Vybrat soubor…"}</button>
  {/snippet}
</Modal>

<style>
  .error-text { color: #c0392b; }
  label { display: block; margin: 0.35rem 0; }
</style>
