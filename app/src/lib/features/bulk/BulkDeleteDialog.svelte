<script lang="ts">
  // Hromadné mazání osob. Smazání je jeden krok historie, jde vrátit tlačítkem Zpět.
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import type { Edited } from "$lib/types";
  import type { FeatureProps } from "../types";
  import { errorText } from "../search/api";
  import ConfirmButton from "../groups/ConfirmButton.svelte";
  import PeopleSelection from "./PeopleSelection.svelte";

  let { app, onclose }: FeatureProps = $props();
  // na začátku vybraná osoba z hlavního okna
  const start = untrack(() => app.selected);
  let selected = $state<Set<number>>(new Set(start !== null ? [start] : []));
  let error = $state("");

  async function remove() {
    error = "";
    try {
      const edited = await invoke<Edited<number>>("delete_persons", { ids: [...selected] });
      app.applyEdited(edited as Edited<unknown>);
      app.notify(`Smazáno osob: ${edited.value}. Vrátit jde tlačítkem Zpět (↶).`);
      onclose();
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<Modal title="Hromadné mazání" {onclose} wide>
  <PeopleSelection people={app.people} bind:selected onerror={(m) => (error = m)} />
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet footer()}
    <button onclick={onclose}>Zavřít</button>
    <ConfirmButton
      label={`Smazat vybrané (${selected.size})`}
      question={`Opravdu smazat ${selected.size} vybraných osob?`}
      yes="Smazat"
      disabled={!selected.size}
      onconfirm={remove}
    />
  {/snippet}
</Modal>

<style>
  .error { color: #c0392b; }
</style>
