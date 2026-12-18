<script lang="ts">
  import { t } from "$lib/i18n";
  // Úprava svazku: druh (manželství, partneři, rozvod) a jeho události.
  import EventsEditor from "./EventsEditor.svelte";
  import Modal from "./Modal.svelte";
  import { emptyEvent, eventData } from "./edit";
  import { FAMILY_EVENT_KINDS, UNION_KINDS, unionLabel } from "./labels";
  import { invoke } from "@tauri-apps/api/core";
  import type { EventData, Union, Warning } from "./types";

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

  // svelte-ignore state_referenced_locally
  const start = JSON.stringify({ kind, events: $state.snapshot(events) });
  const dirty = () => JSON.stringify({ kind, events: $state.snapshot(events) }) !== start;

  let warnings = $state<Warning[]>([]);
  $effect(() => {
    const snapshot = $state.snapshot(events);
    const timer = setTimeout(async () => {
      warnings = await invoke<Warning[]>("check_family", { family: union.family_id, events: snapshot }).catch(() => []);
    }, 300);
    return () => clearTimeout(timer);
  });
</script>

<Modal title={t().editor.union} {onclose} {dirty} wide>
  <label class="kind">
    {t().editor.unionKind}
    <select bind:value={kind}>
      {#each UNION_KINDS as k}<option value={k}>{unionLabel(k)}</option>{/each}
    </select>
  </label>
  <EventsEditor bind:events kinds={FAMILY_EVENT_KINDS} {warnings} />
  {#snippet footer()}
    <button onclick={onclose}>{t().common.cancel}</button>
    <button class="primary" onclick={() => onsave(kind, $state.snapshot(events) as EventData[])}>{t().common.save}</button>
  {/snippet}
</Modal>

<style>
  .kind { display: flex; gap: 0.75rem; align-items: center; margin-bottom: 1rem; }
</style>
