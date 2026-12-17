<script lang="ts">
  import { t } from "$lib/i18n";
  // Přidání příbuzného: nová osoba, nebo výběr osoby, která už v rodokmenu je.
  import Modal from "./Modal.svelte";
  import PersonEditor from "./PersonEditor.svelte";
  import PersonPicker from "./PersonPicker.svelte";
  import type { PersonData, PersonSummary, RelativeSource, Warning } from "./types";

  let {
    title,
    initial,
    people,
    exclude,
    customLabels,
    check,
    onsave,
    onclose,
  }: {
    title: string;
    initial: PersonData;
    people: PersonSummary[];
    exclude: number[];
    customLabels: string[];
    check?: (data: PersonData) => Promise<Warning[]>;
    onsave: (source: RelativeSource) => void;
    onclose: () => void;
  } = $props();

  let mode = $state<"new" | "existing">("new");
  // svelte-ignore state_referenced_locally
  let data = $state<PersonData>($state.snapshot(initial) as PersonData);
  let selected = $state<number | null>(null);

  const canSave = $derived(mode === "new" || selected !== null);

  function save() {
    if (mode === "new") onsave({ new: $state.snapshot(data) as PersonData });
    else if (selected !== null) onsave({ existing: selected });
  }
</script>

<Modal {title} {onclose} wide={mode === "new"}>
  <div class="tabs">
    <button class:on={mode === "new"} onclick={() => (mode = "new")}>{t().editor.newPerson}</button>
    <button class:on={mode === "existing"} onclick={() => (mode = "existing")}>{t().editor.existingPerson}</button>
  </div>
  {#if mode === "new"}
    <PersonEditor bind:data {customLabels} {check} compact />
  {:else}
    <PersonPicker {people} {exclude} bind:selected onpick={save} />
  {/if}
  {#snippet footer()}
    <button onclick={onclose}>{t().common.cancel}</button>
    <button class="primary" onclick={save} disabled={!canSave}>{t().common.add}</button>
  {/snippet}
</Modal>

<style>
  .tabs { display: flex; gap: 0.25rem; margin-bottom: 1rem; }
  .tabs button.on { background: color-mix(in srgb, var(--accent) 18%, var(--panel)); border-color: var(--accent); }
</style>
