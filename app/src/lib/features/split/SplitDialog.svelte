<script lang="ts">
  // Oddělení rodokmenu: nový rodokmen jen z vybraných osob. Původní rodokmen se nemění.
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import type { TreeOverview } from "$lib/types";
  import type { FeatureProps } from "../types";
  import { errorText } from "../search/api";
  import PeopleSelection from "../bulk/PeopleSelection.svelte";
  import ConfirmButton from "../groups/ConfirmButton.svelte";

  let { app, onclose }: FeatureProps = $props();
  // na začátku vybraná osoba z hlavního okna
  const start = untrack(() => app.selected);
  let selected = $state<Set<number>>(new Set(start !== null ? [start] : []));
  let error = $state("");

  async function split() {
    error = "";
    try {
      const tree = await invoke<TreeOverview>("extract_tree", { ids: [...selected] });
      app.showTree(tree);
      app.notify("Nový rodokmen z vybraných osob. Uložte ho tlačítkem „Uložit…“.");
      onclose();
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<Modal title="Nový rodokmen z vybraných osob" {onclose} wide>
  <p class="muted small">
    Vyberte osoby, které má nový rodokmen obsahovat. Přenesou se s fotkami, dokumenty a skupinami;
    vazby na nevybrané osoby se vynechají. Otevřený rodokmen zůstane beze změny{app.tree?.path ? " ve svém souboru" : ""}.
  </p>
  <PeopleSelection people={app.people} bind:selected onerror={(m) => (error = m)} />
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet footer()}
    <button onclick={onclose}>Zavřít</button>
    {#if app.tree?.unsaved_import}
      <!-- neuložený rodokmen by se nahrazením ztratil: zeptat se přímo tady -->
      <ConfirmButton
        label={`Vytvořit nový rodokmen (${selected.size})`}
        question="Otevřený rodokmen není uložený a jeho změny se ztratí. Pokračovat?"
        yes="Pokračovat"
        disabled={!selected.size}
        onconfirm={split}
      />
    {:else}
      <button class="primary" disabled={!selected.size} onclick={split}>Vytvořit nový rodokmen ({selected.size})</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .error { color: #c0392b; }
</style>
