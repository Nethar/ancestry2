<script lang="ts">
  import { enterNext } from "./enterNext";
  import { weekdayOf } from "./weekday";
  import { t } from "$lib/i18n";
  // Seznam událostí ve formuláři: druh, datum, místo, popis a doplňující údaje.
  import { emptyEvent } from "./edit";
  import DateField from "./features/date-input/DateField.svelte";
  import CitationsEditor from "./features/sources/CitationsEditor.svelte";
  import PersonLink from "./features/sources/PersonLink.svelte";
  import { EVENT_DETAILS, detailLabel, eventLabel } from "./labels";
  import type { EventData, Warning } from "./types";

  let {
    events = $bindable(),
    kinds,
    warnings = [],
    exclude = [],
  }: {
    events: EventData[];
    kinds: string[];
    warnings?: Warning[];
    /** Druhy upravované jinde (období bydliště, vzdělání a zaměstnání). */
    exclude?: readonly string[];
  } = $props();

  let adding = $state("");

  function add(kind: string) {
    if (!kind) return;
    events.push(emptyEvent(kind === "__custom" ? "" : kind));
    adding = "";
  }

  function detailKinds(e: EventData): string[] {
    return EVENT_DETAILS[e.kind] ?? [];
  }

  /** Údaje, které jsou osobou (dají se propojit s osobou rodokmenu). */
  const PERSON_DETAILS = ["godparent", "officiant", "witness", "witnesses"];
</script>

<div class="events" use:enterNext>
  {#each events as e, i (i)}
    {#if !exclude.includes(e.kind)}
    <div class="event">
      <div class="row">
        {#if kinds.includes(e.kind)}
          <span class="kind">{eventLabel(e.kind)}</span>
        {:else}
          <input class="kind" bind:value={e.kind} placeholder={t().editor.eventKind} />
        {/if}
        <DateField bind:value={e.date} bad={warnings.some((w) => w.event === i)} placeholder={t().editor.datePlaceholder} />
        <span class="weekday">{weekdayOf(e.date) ?? ""}</span>
        <button class="icon" title={t().editor.removeEvent} onclick={() => events.splice(i, 1)}>✕</button>
      </div>
      <div class="row indent">
        <input bind:value={e.place} placeholder={t().editor.place} list="places" />
        <input bind:value={e.description} placeholder={e.kind === "occupation" ? t().editor.occupation : e.kind === "education" ? t().editor.school : t().editor.description} list="sg-desc-{e.kind}" />
      </div>
      {#each warnings.filter((w) => w.event === i) as w}
        <div class="row indent warning">⚠ {w.message}</div>
      {/each}
      {#each e.details as d, j (j)}
        <div class="row indent">
          <span class="detail-label">{detailLabel(d.kind)}</span>
          <input bind:value={d.value} list="sg-detail-{d.kind}" />
          {#if PERSON_DETAILS.includes(d.kind)}<PersonLink bind:detail={e.details[j]} />{/if}
          <button class="icon" title={t().editor.removeDetail} onclick={() => e.details.splice(j, 1)}>✕</button>
        </div>
      {/each}
      <div class="indent citations">
        <CitationsEditor bind:citations={e.citations} />
      </div>
      {#if detailKinds(e).length}
        <div class="row indent add-detail">
          {#each detailKinds(e) as k}
            <button class="link" onclick={() => e.details.push({ kind: k, value: "" })}>+ {detailLabel(k)}</button>
          {/each}
        </div>
      {/if}
    </div>
    {/if}
  {/each}
  <select bind:value={adding} onchange={() => add(adding)}>
    <option value="">{t().editor.addEvent}</option>
    {#each kinds.filter((k) => !exclude.includes(k)) as k}<option value={k}>{eventLabel(k)}</option>{/each}
    <option value="__custom">{t().editor.otherEvent}</option>
  </select>
</div>

<style>
  .events { display: flex; flex-direction: column; gap: 0.6rem; }
  .event { display: flex; flex-direction: column; gap: 0.3rem; padding-bottom: 0.6rem; border-bottom: 1px solid var(--border); }
  .row { display: flex; gap: 0.4rem; align-items: center; }
  .row > input { flex: 1; min-width: 0; }
  .indent { margin-left: 7rem; }
  .kind { width: 6.5rem; flex: none !important; font-weight: 500; }
  .detail-label { width: 6rem; color: var(--muted); font-size: 0.85rem; }
  .add-detail { gap: 0.75rem; }
  .citations { display: flex; flex-direction: column; gap: 0.3rem; }
  .icon { border: none; background: transparent; color: var(--muted); padding: 0.2rem 0.4rem; }
  .link { border: none; background: transparent; color: var(--accent); padding: 0; font-size: 0.85rem; }
  select { align-self: flex-start; }
  .warning { color: #9a6700; font-size: 0.85rem; }
  .weekday { width: 4.5rem; flex: none; color: var(--muted); font-size: 0.8rem; }
  .weekday:empty { display: none; }
</style>
