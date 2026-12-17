<script lang="ts">
  // Úprava svazku: druh (manželství, partneři, rozvod) a jeho události.
  import EventsEditor from "./EventsEditor.svelte";
  import Modal from "./Modal.svelte";
  import { emptyEvent, eventData } from "./edit";
  import { FAMILY_EVENT_KINDS, UNION_KINDS, unionLabel } from "./labels";
  import type { EventData, Union } from "./types";

  let {
    union,
    onsave,
    onclose,
  }: { union: Union; onsave: (kind: string, events: EventData[]) => void; onclose: () => void } =
    $props();

  // svelte-ignore state_referenced_locally
  let kind = $state(union.kind);
  // svelte-ignore state_referenced_locally
  let events = $state<EventData[]>(
    union.events.length ? union.events.map(eventData) : [emptyEvent("marriage")],
  );
</script>

<Modal title="Svazek" {onclose} wide>
  <label class="kind">
    Druh svazku
    <select bind:value={kind}>
      {#each UNION_KINDS as k}<option value={k}>{unionLabel(k)}</option>{/each}
    </select>
  </label>
  <EventsEditor bind:events kinds={FAMILY_EVENT_KINDS} />
  {#snippet footer()}
    <button onclick={onclose}>Zrušit</button>
    <button class="primary" onclick={() => onsave(kind, $state.snapshot(events) as EventData[])}>Uložit</button>
  {/snippet}
</Modal>

<style>
  .kind { display: flex; gap: 0.75rem; align-items: center; margin-bottom: 1rem; }
</style>
