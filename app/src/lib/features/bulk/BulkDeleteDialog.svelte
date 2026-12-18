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
  import { announceDeleted } from "$lib/deleted.svelte";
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
      announceDeleted(tx().deleted(edited.value), edited, true);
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
    <button class="danger" disabled={!selected.size} onclick={remove}>{tx().deleteSelected(selected.size)}</button>
  {/snippet}
</Modal>

<style>
  .error { color: var(--danger); }
  .danger:not(:disabled) { color: var(--danger); }
</style>
