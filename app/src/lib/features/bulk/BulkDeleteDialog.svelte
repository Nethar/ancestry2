<script lang="ts">
  import { t } from "$lib/i18n";
  import { tx } from "./texts";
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
      app.notify(tx().deleted(edited.value));
      onclose();
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<Modal title={tx().title} {onclose} wide>
  <PeopleSelection people={app.people} bind:selected onerror={(m) => (error = m)} />
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet footer()}
    <button onclick={onclose}>{t().common.close}</button>
    <ConfirmButton
      label={tx().deleteSelected(selected.size)}
      question={tx().deleteQuestion(selected.size)}
      yes={tx().delete}
      disabled={!selected.size}
      onconfirm={remove}
    />
  {/snippet}
</Modal>

<style>
  .error { color: var(--danger); }
</style>
