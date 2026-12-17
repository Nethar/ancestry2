<script lang="ts">
  // Formuláře osob v PDF (jako „Formulář“ v Ancestry 1): pro vybranou osobu,
  // pro všechny, pro osoby s méně než X % vyplněných údajů, nebo prázdný
  // formulář k ručnímu vyplnění. Chybějící údaje mají linku k dopsání.
  import { invoke } from "@tauri-apps/api/core";
  import { save } from "@tauri-apps/plugin-dialog";
  import Modal from "$lib/Modal.svelte";
  import type { FeatureProps } from "../types";

  let { app, onclose }: FeatureProps = $props();

  type Scope = "person" | "all" | "below" | "blank";
  // svelte-ignore state_referenced_locally
  let scope = $state<Scope>(app.selected !== null ? "person" : "all");
  let percent = $state(Number(localStorage.getItem("formsBelow") ?? 50));
  let count = $state<number | null>(null);
  let busy = $state(false);
  let error = $state("");

  const person = $derived(app.people.find((p) => p.id === app.selected) ?? null);
  const personName = $derived(person ? `${person.given} ${person.surname}`.trim() || "(bez jména)" : "");

  function selection() {
    if (scope === "person") return { person: { id: app.selected } };
    if (scope === "below") return { below: { percent: Math.max(0, Math.min(100, Math.round(percent))) } };
    return scope;
  }

  $effect(() => {
    localStorage.setItem("formsBelow", String(percent));
    const sel = selection();
    if (scope === "person" && app.selected === null) {
      count = 0;
      return;
    }
    invoke<number>("person_forms_count", { selection: sel })
      .then((n) => (count = n))
      .catch(() => (count = null));
  });

  function plural(n: number) {
    return n === 1 ? "formulář" : n >= 2 && n <= 4 ? "formuláře" : "formulářů";
  }

  async function run(path: string | null) {
    busy = true;
    error = "";
    try {
      const pages = await invoke<number>("person_forms_pdf", { selection: selection(), path });
      if (path) {
        app.notify(`Uloženo ${pages} ${pages === 1 ? "stránka" : pages < 5 ? "stránky" : "stránek"} formulářů.`);
        onclose();
      }
    } catch (e) {
      error = (e as { message?: string })?.message ?? String(e);
    } finally {
      busy = false;
    }
  }

  async function exportPdf() {
    const name = scope === "person" && personName ? `Formulář – ${personName}` : scope === "blank" ? "Prázdný formulář" : "Formuláře osob";
    const path = await save({
      defaultPath: `${name.replace(/[\\/:*?"<>|]/g, "_")}.pdf`,
      filters: [{ name: "Dokument PDF", extensions: ["pdf"] }],
    });
    if (path) await run(path);
  }
</script>

<Modal title="Formuláře osob" {onclose}>
  <div class="form">
    <p class="muted">Formulář shrne údaje osoby na stránku A4. Chybějící údaje mají linku, takže je jde dopsat rukou, třeba při návštěvě příbuzných nebo v archivu.</p>
    <fieldset>
      <legend>Pro koho</legend>
      <label><input type="radio" bind:group={scope} value="person" disabled={app.selected === null} /> Vybraná osoba{personName ? `: ${personName}` : ""}</label>
      <label><input type="radio" bind:group={scope} value="all" /> Všechny osoby</label>
      <label>
        <input type="radio" bind:group={scope} value="below" /> Osoby, které mají vyplněno méně než
        <input class="num" type="number" min="1" max="100" bind:value={percent} onfocus={() => (scope = "below")} aria-label="Procento vyplněných údajů" /> % důležitých údajů
      </label>
      <label><input type="radio" bind:group={scope} value="blank" /> Prázdný formulář k vyplnění</label>
    </fieldset>
    {#if count !== null}
      <p class="note">{count ? `Vytvoří se ${count} ${plural(count)}.` : "Žádná osoba nevyhovuje zadání."}</p>
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
  </div>
  {#snippet footer()}
    <button onclick={onclose}>Zavřít</button>
    <button onclick={exportPdf} disabled={busy || !count}>Uložit PDF…</button>
    <button class="primary" onclick={() => run(null)} disabled={busy || !count}>{busy ? "Připravuji…" : "Tisknout…"}</button>
  {/snippet}
</Modal>

<style>
  .form { display: flex; flex-direction: column; gap: 0.75rem; }
  p { margin: 0; }
  .muted, .note { color: var(--muted); font-size: 0.9rem; }
  fieldset { border: 1px solid var(--border); border-radius: 0.5rem; padding: 0.5rem 0.75rem; display: flex; flex-direction: column; gap: 0.45rem; }
  legend { font-size: 0.85rem; color: var(--muted); padding: 0 0.3rem; }
  label { display: flex; align-items: center; gap: 0.45rem; flex-wrap: wrap; }
  .num { width: 4.5rem; }
  .error { color: #c0392b; }
</style>
