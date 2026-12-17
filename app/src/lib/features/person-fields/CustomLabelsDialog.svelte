<script lang="ts">
  // Názvy vlastních údajů osob (v Ancestry 1 tlačítko „Definuj“). Platí pro celý
  // rodokmen; každá změna je samostatný krok, který jde vrátit tlačítkem Zpět.
  import { invoke } from "@tauri-apps/api/core";
  import Modal from "../../Modal.svelte";
  import type { Edited, UiError } from "../../types";

  let {
    labels,
    apply,
    onclose,
    focus = null,
  }: {
    labels: string[];
    apply: (edited: Edited<unknown>) => void;
    onclose: () => void;
    /** Číslo údaje (1–5), jehož pole dostane kurzor. */
    focus?: number | null;
  } = $props();

  let values = $state(Array.from({ length: 5 }, (_, i) => labels[i] ?? ""));
  let error = $state("");

  async function save() {
    error = "";
    try {
      for (let i = 0; i < 5; i++) {
        if (values[i].trim() !== (labels[i] ?? "").trim()) {
          apply(await invoke<Edited<unknown>>("set_custom_label", { index: i + 1, label: values[i] }));
        }
      }
      onclose();
    } catch (e) {
      error = (e as UiError).message ?? String(e);
    }
  }

  function autofocus(node: HTMLInputElement, i: number) {
    if (focus === i + 1 || (focus === null && i === 0)) node.focus();
  }
</script>

<Modal title="Názvy vlastních údajů" {onclose}>
  <p class="hint">Vlastní údaje si můžete pojmenovat podle sebe (např. Výška, Číslo hrobu). Název platí pro všechny osoby rodokmenu.</p>
  <div class="grid">
    {#each values as _, i}
      <label for="custom-label-{i + 1}">Vlastní údaj {i + 1}</label>
      <input
        id="custom-label-{i + 1}"
        bind:value={values[i]}
        placeholder="bez názvu"
        use:autofocus={i}
        onkeydown={(e) => e.key === "Enter" && save()}
      />
    {/each}
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet footer()}
    <button onclick={onclose}>Zrušit</button>
    <button class="primary" onclick={save}>Uložit</button>
  {/snippet}
</Modal>

<style>
  .hint { margin: 0 0 0.75rem; color: var(--muted); font-size: 0.85rem; max-width: 28rem; }
  .grid { display: grid; grid-template-columns: auto 1fr; gap: 0.4rem 0.75rem; align-items: center; }
  label { color: var(--muted); font-size: 0.9rem; }
  .error { color: #b42318; }
</style>
