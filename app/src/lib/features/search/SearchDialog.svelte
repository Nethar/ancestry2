<script lang="ts">
  // Rozšířené hledání (v Ancestry 1 „Hledat“): slova ve zvolených polích nebo data událostí.
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import { displayName, lifespan } from "$lib/labels";
  import type { FeatureProps } from "../types";
  import { DATE_FIELDS, TEXT_FIELDS, errorText, fieldLabel, type SearchResult } from "./api";
  import { last } from "./state.svelte";

  let { app, onclose }: FeatureProps = $props();
  let error = $state("");
  let busy = $state(false);

  // výsledky z dřívějška platí jen pro nezměněný rodokmen
  untrack(() => {
    if (last.version !== app.version) last.result = null;
  });

  const allText = TEXT_FIELDS.flatMap((g) => g.fields.map(([f]) => f));

  async function run() {
    error = "";
    busy = true;
    try {
      last.result =
        last.tab === "text"
          ? await invoke<SearchResult>("search_text", { query: { text: last.text, fields: last.fields } })
          : await invoke<SearchResult>("search_dates", {
              query: { fields: last.dateFields, mode: last.mode, from: last.from, to: last.to },
            });
      last.version = app.version;
    } catch (e) {
      error = errorText(e);
      last.result = null;
    } finally {
      busy = false;
    }
  }

  function open(id: number) {
    app.go(id);
    onclose();
  }
</script>

<Modal title="Hledat" {onclose} wide>
  <div class="tabs">
    <button class:on={last.tab === "text"} onclick={() => ((last.tab = "text"), (last.result = null))}>Slova</button>
    <button class:on={last.tab === "date"} onclick={() => ((last.tab = "date"), (last.result = null))}>Data</button>
  </div>
  <form
    onsubmit={(e) => {
      e.preventDefault();
      run();
    }}
  >
    {#if last.tab === "text"}
      <div class="row">
        <!-- svelte-ignore a11y_autofocus -->
        <input class="grow" type="search" bind:value={last.text} placeholder="Hledaná slova (např. kovář Třebíč)" aria-label="Hledaná slova" autofocus />
        <button class="primary" type="submit" disabled={busy}>Hledat</button>
      </div>
      <div class="fields">
        {#each TEXT_FIELDS as g}
          <fieldset>
            <legend>{g.title}</legend>
            {#each g.fields as [f, label]}
              <label><input type="checkbox" bind:group={last.fields} value={f} /> {label}</label>
            {/each}
          </fieldset>
        {/each}
      </div>
      <p class="muted small">
        Hledá se bez ohledu na velká písmena a diakritiku. Při více slovech musí osoba obsahovat všechna.
        <button type="button" class="link" onclick={() => (last.fields = [...allText])}>Vybrat vše</button>
        <button type="button" class="link" onclick={() => (last.fields = [])}>Zrušit výběr</button>
      </p>
    {:else}
      <div class="row">
        <select bind:value={last.mode} aria-label="Jak hledat">
          <option value="exact">přesně</option>
          <option value="between">od – do</option>
          <option value="after">po (včetně)</option>
          <option value="before">před (včetně)</option>
        </select>
        <!-- svelte-ignore a11y_autofocus -->
        <input bind:value={last.from} placeholder="např. 12.3.1890, 3.1890, 1890" aria-label="Datum" autofocus />
        {#if last.mode === "between"}
          <span>–</span>
          <input bind:value={last.to} placeholder="do" aria-label="Datum do" />
        {/if}
        <button class="primary" type="submit" disabled={busy}>Hledat</button>
      </div>
      <div class="row wrap">
        {#each DATE_FIELDS as [f, label]}
          <label><input type="checkbox" bind:group={last.dateFields} value={f} /> {label}</label>
        {/each}
      </div>
      <p class="muted small">Neúplná a přibližná data (jen rok, „okolo 1890“) vyhovují, když se mohou s hledaným datem překrývat.</p>
    {/if}
  </form>

  {#if error}<p class="error">{error}</p>{/if}

  {#if last.result}
    <h3>
      Nalezeno: {last.result.total}
      {#if last.result.total > last.result.hits.length}<span class="muted small">(zobrazeno prvních {last.result.hits.length})</span>{/if}
    </h3>
    <ul class="hits">
      {#each last.result.hits as h (h.person.id)}
        <li>
          <button onclick={() => open(h.person.id)} title="Zobrazit kartu osoby">
            <span class="sex {h.person.sex}"></span>
            <span class="name">{displayName(h.person)}</span>
            <span class="muted small">{lifespan(h.person)}</span>
            <span class="matches small">
              {#each h.matches as m}<span><em>{fieldLabel(m.field)}:</em> {m.value}</span>{/each}
            </span>
          </button>
        </li>
      {:else}
        <li class="muted">Nikdo nevyhovuje.</li>
      {/each}
    </ul>
  {/if}
  {#snippet footer()}
    <button onclick={onclose}>Zavřít</button>
  {/snippet}
</Modal>

<style>
  .tabs { display: flex; gap: 0.25rem; margin-bottom: 0.75rem; }
  .tabs button.on { background: color-mix(in srgb, var(--accent) 18%, var(--panel)); font-weight: 600; }
  .row { display: flex; gap: 0.5rem; align-items: center; margin-bottom: 0.6rem; }
  .row.wrap { flex-wrap: wrap; gap: 0.4rem 1rem; }
  .grow { flex: 1; }
  .fields { display: grid; grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr)); gap: 0.5rem; }
  fieldset { border: 1px solid var(--border); border-radius: 0.4rem; padding: 0.3rem 0.6rem 0.5rem; margin: 0; display: flex; flex-direction: column; gap: 0.15rem; }
  legend { color: var(--muted); font-size: 0.8rem; }
  label { font-size: 0.9rem; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .link { border: none; background: transparent; text-decoration: underline; color: inherit; padding: 0 0.3rem; }
  .error { color: #c0392b; }
  h3 { font-size: 0.95rem; margin: 1rem 0 0.4rem; }
  .hits { list-style: none; margin: 0; padding: 0; max-height: 22rem; overflow-y: auto; border: 1px solid var(--border); border-radius: 0.4rem; }
  .hits li.muted { padding: 0.5rem; }
  .hits button {
    width: 100%; text-align: left; border: none; border-radius: 0; background: transparent; padding: 0.35rem 0.6rem;
    display: grid; grid-template-columns: 0.6rem auto 1fr; column-gap: 0.5rem; align-items: baseline;
  }
  .hits button:hover { background: color-mix(in srgb, var(--accent) 10%, transparent); }
  .matches { grid-column: 2 / 4; display: flex; flex-wrap: wrap; gap: 0 1rem; color: var(--muted); }
  .matches em { font-style: normal; }
  .sex { width: 0.5rem; height: 0.5rem; border-radius: 50%; background: #9aa1ab; align-self: center; }
  .sex.Male { background: #4a86e8; }
  .sex.Female { background: #e06c9f; }
</style>
