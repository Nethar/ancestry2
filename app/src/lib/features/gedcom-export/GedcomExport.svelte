<script lang="ts">
  // Export GEDCOM 5.5.1 nebo 7.0, s fotkami ve složce vedle souboru nebo v balíčku GEDZIP.
  import { invoke } from "@tauri-apps/api/core";
  import { save } from "@tauri-apps/plugin-dialog";
  import Modal from "$lib/Modal.svelte";
  import type { UiError } from "$lib/types";
  import type { FeatureProps } from "../types";

  let { app, onclose }: FeatureProps = $props();

  const saved = (() => {
    try {
      return JSON.parse(localStorage.getItem("gedcom-export") ?? "{}");
    } catch {
      return {};
    }
  })();
  let version = $state<"V551" | "V70">(saved.version ?? "V551");
  let gedzip = $state<boolean>(saved.gedzip ?? false);
  let embedded = $state<boolean>(saved.embedded ?? true);
  let linked = $state<boolean>(saved.linked ?? true);
  let privateLiving = $state<boolean>(saved.privateLiving ?? false);
  let busy = $state(false);
  let failed = $state("");

  async function run() {
    const name = app.tree?.name || "rodokmen";
    const ext = gedzip ? "gdz" : "ged";
    const path = await save({
      defaultPath: `${name}.${ext}`,
      filters: [gedzip ? { name: "Balíček GEDZIP", extensions: ["gdz"] } : { name: "GEDCOM", extensions: ["ged"] }],
    });
    if (!path) return;
    localStorage.setItem("gedcom-export", JSON.stringify({ version, gedzip, embedded, linked, privateLiving }));
    busy = true;
    failed = "";
    try {
      const r = await invoke<{ people: number; families: number; files: number }>("gedcom_export", {
        path,
        options: { version, embedded_media: embedded, linked_media: linked, private_living: privateLiving, media_dir: "" },
      });
      const files = r.files ? (gedzip ? `, ${r.files} souborů v balíčku` : `, ${r.files} souborů ve složce vedle`) : "";
      app.notify(`Uloženo: ${r.people} osob, ${r.families} rodin${files}.`);
      onclose();
    } catch (e) {
      failed = (e as UiError).message ?? String(e);
    } finally {
      busy = false;
    }
  }
</script>

<Modal title="Export GEDCOM" {onclose}>
  <p class="small">GEDCOM je společný formát programů na rodokmeny. Exportují se osoby, jména, události, údaje, poznámky, prameny, rodiny, fotky a soubory.</p>
  <fieldset>
    <legend>Verze</legend>
    <label><input type="radio" bind:group={version} value="V551" /> GEDCOM 5.5.1 – umí ho téměř každý program (doporučeno)</label>
    <label><input type="radio" bind:group={version} value="V70" /> GEDCOM 7.0 – nejnovější verze</label>
  </fieldset>
  <fieldset>
    <legend>Fotky a soubory</legend>
    <label><input type="checkbox" bind:checked={embedded} /> soubory uložené přímo v rodokmenu</label>
    <label><input type="checkbox" bind:checked={linked} /> odkazy na soubory na disku</label>
    <label><input type="checkbox" bind:checked={gedzip} /> vše v jednom souboru (balíček GEDZIP .gdz)</label>
    <p class="muted small">{gedzip ? "GEDCOM i soubory budou v jednom balíčku." : "Soubory se uloží do složky vedle souboru GEDCOM."}</p>
  </fieldset>
  <label><input type="checkbox" bind:checked={privateLiving} /> u žijících osob jen jméno a vazby (ochrana soukromí)</label>
  {#if failed}<p class="error-text">{failed}</p>{/if}
  {#snippet footer()}
    <button onclick={onclose}>Zrušit</button>
    <button class="primary" onclick={run} disabled={busy}>{busy ? "Ukládám…" : "Uložit…"}</button>
  {/snippet}
</Modal>

<style>
  .error-text { color: #c0392b; }
  fieldset { border: 1px solid var(--border); border-radius: 0.45rem; margin: 0.6rem 0; padding: 0.4rem 0.7rem; }
  legend { font-size: 0.85rem; padding: 0 0.3rem; }
  label { display: block; margin: 0.3rem 0; }
</style>
