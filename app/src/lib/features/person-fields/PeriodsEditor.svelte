<script lang="ts">
  // Seznam období jednoho druhu (bydliště, vzdělání, zaměstnání) jako v Ancestry 1:
  // text, od, do, hlavní položka, ruční pořadí, přidání a odebrání.
  import { emptyEvent } from "../../edit";
  import type { EventData, Warning } from "../../types";
  import {
    MAIN_FIELD,
    MAIN_PLACEHOLDER,
    PERIOD_TITLES,
    SECOND_PLACEHOLDER,
    indexesOf,
    joinPeriod,
    markPrimary,
    move,
    primaryIndex,
    splitPeriod,
  } from "./periods";

  let {
    events = $bindable(),
    kind,
    warnings = [],
  }: { events: EventData[]; kind: string; warnings?: Warning[] } = $props();

  const rows = $derived(indexesOf(events, kind));
  const primary = $derived(primaryIndex(events, kind));
  const main = $derived(MAIN_FIELD[kind]);
  const second = $derived(main === "place" ? "description" : "place");
  const mainList = $derived(main === "place" ? "places" : `sg-desc-${kind}`);
  const secondList = $derived(second === "place" ? "places" : `sg-desc-${kind}`);

  function setPeriod(i: number, part: "from" | "to", value: string) {
    const p = splitPeriod(events[i].date);
    p[part] = value;
    events[i].date = joinPeriod(p.from, p.to);
  }

  let focusNext: number | null = null;
  function add() {
    events.push(emptyEvent(kind));
    focusNext = events.length - 1;
  }

  function focusOnMount(node: HTMLInputElement, i: number) {
    if (focusNext === i) {
      node.focus();
      focusNext = null;
    }
  }
</script>

<div class="periods" data-kind={kind}>
  <div class="head">
    <h4>{PERIOD_TITLES[kind]}</h4>
    <button class="link" onclick={add}>+ Přidat</button>
  </div>
  {#each rows as i, n (i)}
    {@const p = splitPeriod(events[i].date)}
    <div class="row" class:primary={i === primary}>
      <label class="prim" title="Hlavní položka (zobrazí se na kartě a ve stromech)">
        <input
          type="radio"
          name="primary-{kind}"
          checked={i === primary}
          aria-label="Hlavní"
          onchange={() => markPrimary(events, i)}
        />
      </label>
      <input
        class="main"
        bind:value={events[i][main]}
        placeholder={MAIN_PLACEHOLDER[kind]}
        list={mainList}
        use:focusOnMount={i}
      />
      <input
        class="date"
        value={p.from}
        placeholder="od"
        aria-label="Od"
        oninput={(e) => setPeriod(i, "from", e.currentTarget.value)}
      />
      <input
        class="date"
        value={p.to}
        placeholder="do"
        aria-label="Do"
        oninput={(e) => setPeriod(i, "to", e.currentTarget.value)}
      />
      <button class="icon" title="Posunout výš" disabled={n === 0} onclick={() => move(events, i, -1)}>▲</button>
      <button class="icon" title="Posunout níž" disabled={n === rows.length - 1} onclick={() => move(events, i, 1)}>▼</button>
      <button class="icon" title="Odebrat" onclick={() => events.splice(i, 1)}>✕</button>
    </div>
    <div class="row second">
      <input bind:value={events[i][second]} placeholder={SECOND_PLACEHOLDER[kind]} list={secondList} />
    </div>
    {#each warnings.filter((w) => w.event === i) as w}
      <div class="row second warning">⚠ {w.message}</div>
    {/each}
  {/each}
</div>

<style>
  .periods { display: flex; flex-direction: column; gap: 0.25rem; margin-bottom: 0.6rem; }
  .head { display: flex; align-items: baseline; gap: 0.75rem; }
  h4 { margin: 0; font-size: 0.85rem; font-weight: 600; }
  .row { display: flex; gap: 0.3rem; align-items: center; }
  .row > input { min-width: 0; }
  .main { flex: 2; }
  .date { width: 6.5rem; flex: none; }
  .second { margin-left: 1.6rem; margin-bottom: 0.3rem; }
  .second input { flex: 1; font-size: 0.85rem; }
  .prim { width: 1.3rem; display: flex; justify-content: center; }
  .primary .main { font-weight: 600; }
  .icon { border: none; background: transparent; color: var(--muted); padding: 0.2rem 0.3rem; }
  .icon:disabled { opacity: 0.3; }
  .warning { color: #9a6700; font-size: 0.85rem; }
  .link { border: none; background: transparent; color: var(--accent); padding: 0; font-size: 0.85rem; }
</style>
