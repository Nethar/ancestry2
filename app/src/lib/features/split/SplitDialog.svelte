<script lang="ts">
  import { t } from "$lib/i18n";
  import { tx } from "./texts";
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
      app.notify(tx().done);
      onclose();
    } catch (e) {
      error = errorText(e);
    }
  }
</script>

<Modal title={tx().title} {onclose} wide>
  <p class="muted small">
    {tx().intro(!!app.tree?.path)}
  </p>
  <PeopleSelection people={app.people} bind:selected onerror={(m) => (error = m)} />
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet footer()}
    <button onclick={onclose}>{t().common.close}</button>
    {#if app.tree?.unsaved_import}
      <!-- neuložený rodokmen by se nahrazením ztratil: zeptat se přímo tady -->
      <ConfirmButton
        label={tx().create(selected.size)}
        question={tx().unsavedQuestion}
        yes={tx().continue}
        disabled={!selected.size}
        onconfirm={split}
      />
    {:else}
      <button class="primary" disabled={!selected.size} onclick={split}>{tx().create(selected.size)}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .error { color: var(--danger); }
</style>
