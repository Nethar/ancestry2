<script lang="ts">
  // Úprava historických událostí v pozadí časové osy: výchozí lze vypnout,
  // vlastní přidat, upravit a odebrat. Ukládá se hned (localStorage).
  import Modal from "$lib/Modal.svelte";
  import { tx } from "./texts";
  import { DEFAULT_EVENTS, loadStored, parseYear, saveStored } from "./history";
  import type { HistoryEvent } from "./types";

  let { onclose, onchange }: { onclose: () => void; onchange: () => void } = $props();

  const stored = loadStored();
  let off = $state<string[]>(stored.off);
  let custom = $state<HistoryEvent[]>(stored.custom);

  function persist() {
    saveStored({ off: $state.snapshot(off), custom: $state.snapshot(custom) as HistoryEvent[] });
    onchange();
  }

  function toggle(id: string, on: boolean) {
    off = on ? off.filter((x) => x !== id) : [...off, id];
    persist();
  }

  function add() {
    custom = [...custom, { id: `c${Date.now()}`, from: "", to: "", name: "", color: "#0f766e" }];
  }

  function remove(i: number) {
    custom = custom.filter((_, j) => j !== i);
    persist();
  }

  const bad = (raw: string, end: boolean, optional: boolean) =>
    raw.trim() === "" ? !optional : parseYear(raw, end) === null;
</script>

<Modal title={tx().historyDialog} {onclose}>
  <h3>{tx().defaults}</h3>
  <ul class="defaults">
    {#each DEFAULT_EVENTS as e (e.id)}
      <li>
        <label>
          <input type="checkbox" checked={!off.includes(e.id)} onchange={(ev) => toggle(e.id, ev.currentTarget.checked)} />
          <span class="swatch" style:background={e.color}></span>
          {tx().events[e.id]}
          <span class="sub">{e.from.slice(0, 4)}{e.to ? `–${e.to.slice(0, 4)}` : ""}</span>
        </label>
      </li>
    {/each}
  </ul>
  <h3>{tx().custom}</h3>
  {#if custom.length}
    <table>
      <thead>
        <tr><th>{tx().eventName}</th><th>{tx().eventFrom}</th><th title={tx().eventToHint}>{tx().eventTo}</th><th>{tx().eventColor}</th><th></th></tr>
      </thead>
      <tbody>
        {#each custom as e, i (e.id)}
          <tr>
            <td><input class="name" bind:value={e.name} onchange={persist} aria-label={tx().eventName} /></td>
            <td>
              <input class="date" class:bad={bad(e.from, false, false)} bind:value={e.from} onchange={persist}
                title={bad(e.from, false, false) ? tx().badDate : tx().dateHint} aria-label={tx().eventFrom} />
            </td>
            <td>
              <input class="date" class:bad={bad(e.to, true, true)} bind:value={e.to} onchange={persist}
                title={bad(e.to, true, true) ? tx().badDate : tx().eventToHint} aria-label={tx().eventTo} />
            </td>
            <td><input type="color" bind:value={e.color} onchange={persist} aria-label={tx().eventColor} /></td>
            <td><button onclick={() => remove(i)}>{tx().remove}</button></td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
  <p><button onclick={add}>{tx().addEvent}</button> <span class="sub">{tx().dateHint}</span></p>
  {#snippet footer()}
    <button class="primary" onclick={onclose}>{tx().close}</button>
  {/snippet}
</Modal>

<style>
  h3 { margin: 0.4rem 0; font-size: 0.95rem; }
  ul { list-style: none; margin: 0; padding: 0; columns: 2; font-size: 0.88rem; }
  li { break-inside: avoid; padding: 0.05rem 0; }
  .swatch { display: inline-block; width: 0.7rem; height: 0.7rem; border-radius: 2px; vertical-align: middle; }
  .sub { color: var(--muted); font-size: 0.8rem; }
  table { border-collapse: collapse; font-size: 0.88rem; }
  th { text-align: left; font-weight: normal; color: var(--muted); }
  td { padding: 0.1rem 0.2rem; }
  .name { width: 14rem; }
  .date { width: 7rem; }
  .bad { border-color: var(--danger); }
</style>
