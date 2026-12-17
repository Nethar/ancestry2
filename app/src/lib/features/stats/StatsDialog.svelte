<script lang="ts">
  // Statistika rodokmenu a tabulky četností jmen a příjmení s grafy.
  import { invoke } from "@tauri-apps/api/core";
  import Modal from "$lib/Modal.svelte";
  import type { FeatureProps } from "../types";
  import { errorText, MONTHS, printPdf, savePdf, saveText, today, WEEKDAYS, type Block, type PdfDocument } from "../anniversaries/calendar";
  import {
    ageText,
    blocksToText,
    FIELD_LABELS,
    percent,
    SEX_LABELS,
    statsBlocks,
    years,
    type NameField,
    type NameFrequencies,
    type PersonAge,
    type SexFilter,
    type TreeStatistics,
  } from "./stats";

  let { app, onclose }: FeatureProps = $props();

  let tab = $state<"overview" | "calendar" | "names">((localStorage.getItem("statsTab") as "overview") ?? "overview");
  $effect(() => localStorage.setItem("statsTab", tab));
  let error = $state("");

  let stats = $state<TreeStatistics | null>(null);
  $effect(() => {
    void app.version;
    invoke<TreeStatistics>("calendar_statistics", { today: today() })
      .then((s) => (stats = s))
      .catch((e) => (error = errorText(e)));
  });

  // četnosti jmen
  const prefs = (() => {
    try {
      return JSON.parse(localStorage.getItem("nameFrequency") ?? "{}");
    } catch {
      return {};
    }
  })();
  let field = $state<NameField>(prefs.field ?? "given");
  let sex = $state<SexFilter>(prefs.sex ?? "all");
  let splitGiven = $state<boolean>(prefs.splitGiven ?? false);
  let mergeFemale = $state<boolean>(prefs.mergeFemale ?? true);
  let limit = $state<number>(prefs.limit ?? 30);
  let names = $state<NameFrequencies | null>(null);
  $effect(() => {
    localStorage.setItem("nameFrequency", JSON.stringify({ field, sex, splitGiven, mergeFemale, limit }));
  });
  $effect(() => {
    void app.version;
    const options = { field, sex, split_given: splitGiven, merge_female_forms: mergeFemale };
    invoke<NameFrequencies>("calendar_name_frequencies", { options })
      .then((n) => (names = n))
      .catch((e) => (error = errorText(e)));
  });
  const shown = $derived(names ? (limit ? names.rows.slice(0, limit) : names.rows) : []);
  const maxCount = $derived(Math.max(1, ...shown.map((r) => r.count)));

  function go(id: number) {
    app.go(id);
    onclose();
  }

  const title = $derived(`Statistika rodokmenu – ${app.tree?.name ?? ""}`);
  function namesTitle() {
    return `${FIELD_LABELS[field]} (${SEX_LABELS[sex]}) – ${app.tree?.name ?? ""}`;
  }
  function namesBlocks(): Block[] {
    if (!names) return [];
    return [
      { type: "text", text: `Osob se jménem: ${names.total}, různých jmen: ${names.distinct}.` },
      {
        type: "bars",
        bars: shown.map((r) => ({ label: r.name, value: r.count, text: `${r.count} (${percent(r.percent)})` })),
      },
    ];
  }
  function currentDoc(): PdfDocument | null {
    if (tab === "names") return names ? { title: namesTitle(), blocks: namesBlocks() } : null;
    return stats ? { title, subtitle: `Stav k ${today().day}. ${today().month}. ${today().year}`, blocks: statsBlocks(stats) } : null;
  }
  function exportPdf(print: boolean) {
    const doc = currentDoc();
    if (doc) (print ? printPdf : savePdf)(app, doc);
  }
  function exportText() {
    const doc = currentDoc();
    if (!doc) return;
    if (tab === "names" && names) {
      const rows = (limit ? names.rows.slice(0, limit) : names.rows).map((r) => `${r.name}\t${r.count}\t${r.men}\t${r.women}\t${r.percent.toFixed(1)}`);
      saveText(app, ["Jméno\tPočet\tMuži\tŽeny\tProcent", ...rows].join("\n") + "\n", doc.title, "tsv");
    } else saveText(app, blocksToText(doc.title, doc.blocks), doc.title);
  }
</script>

{#snippet who(a: PersonAge | null)}
  {#if a}<button class="person" onclick={() => go(a.person.id)}>{a.person.name}</button> <span class="muted">({a.age})</span>{:else}<span class="muted">–</span>{/if}
{/snippet}

{#snippet bars(rows: [number, number, number][], labels: string[], col: number, heading: string)}
  {@const max = Math.max(1, ...rows.map((r) => r[col]))}
  <div class="chart">
    <h4>{heading}</h4>
    {#each rows as r, i (i)}
      <div class="bar-row" title="{labels[i]}: {r[col]}">
        <span class="bar-label">{labels[i]}</span>
        <span class="bar-track"><span class="bar" style:width="{(r[col] / max) * 100}%"></span></span>
        <span class="bar-value">{r[col]}</span>
      </div>
    {/each}
  </div>
{/snippet}

<Modal title="Statistika" {onclose} wide>
  <div class="tabs" role="tablist">
    <button role="tab" class:active={tab === "overview"} onclick={() => (tab = "overview")}>Přehled</button>
    <button role="tab" class:active={tab === "calendar"} onclick={() => (tab = "calendar")}>Měsíce a dny</button>
    <button role="tab" class:active={tab === "names"} onclick={() => (tab = "names")}>Jména a příjmení</button>
  </div>
  {#if error}<p class="error">{error}</p>{/if}

  {#if tab !== "names" && !stats}
    <p class="muted">Počítám…</p>
  {:else if tab === "overview" && stats}
    <div class="tiles">
      <div class="tile"><strong>{stats.people}</strong><span>osob ({stats.living} žijících)</span></div>
      <div class="tile"><strong>{stats.men}</strong><span>mužů ({stats.men_living} žijících)</span></div>
      <div class="tile"><strong>{stats.women}</strong><span>žen ({stats.women_living} žijících)</span></div>
      <div class="tile"><strong>{stats.generations}</strong><span>generací</span></div>
      <div class="tile"><strong>{stats.marriages}</strong><span>sňatků{stats.divorces ? ` (${stats.divorces} rozvodů)` : ""}</span></div>
      <div class="tile"><strong>{stats.places}</strong><span>míst</span></div>
    </div>
    {#if stats.earliest_birth}
      <p class="small">
        Nejdříve narozený: {@render who(stats.earliest_birth)}, naposledy narozený: {@render who(stats.latest_birth)}
      </p>
    {/if}
    <table class="grid">
      <thead><tr><th></th>{#each stats.groups as g (g.label)}<th>{g.label}</th>{/each}</tr></thead>
      <tbody>
        <tr><th>Nejvyšší věk ze zesnulých</th>{#each stats.groups as g (g.label)}<td>{@render who(g.oldest_deceased)}</td>{/each}</tr>
        <tr><th>Nejnižší věk ze zesnulých</th>{#each stats.groups as g (g.label)}<td>{@render who(g.youngest_deceased)}</td>{/each}</tr>
        <tr><th>Nejstarší žijící</th>{#each stats.groups as g (g.label)}<td>{@render who(g.oldest_living)}</td>{/each}</tr>
        <tr><th>Nejmladší žijící</th>{#each stats.groups as g (g.label)}<td>{@render who(g.youngest_living)}</td>{/each}</tr>
        <tr><th>Průměrná délka života</th>{#each stats.groups as g (g.label)}<td title="z {g.lifespan_count} osob">{years(g.avg_lifespan)}</td>{/each}</tr>
        <tr><th>Průměrný věk při 1. sňatku</th>{#each stats.groups as g (g.label)}<td title="z {g.first_marriage_count} osob">{years(g.avg_first_marriage)}</td>{/each}</tr>
        <tr><th>Průměrný věk při 1. dítěti</th>{#each stats.groups as g (g.label)}<td title="z {g.first_child_count} osob">{years(g.avg_first_child)}</td>{/each}</tr>
        <tr><th>Nejčastější jméno</th>{#each stats.groups as g (g.label)}<td>{g.common_names.length ? `${g.common_names.join(", ")} (${g.common_name_count}×)` : "–"}</td>{/each}</tr>
      </tbody>
    </table>
    {#if stats.records.length}
      <h3>Rekordy</h3>
      <table class="grid">
        <tbody>
          {#each stats.records as r (r.label)}
            <tr>
              <th>{r.label}</th>
              <td>{r.value}</td>
              <td>{#each r.persons as p, i (p.id)}{#if i > 0}, {/if}<button class="person" onclick={() => go(p.id)}>{p.name}</button>{/each}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#if stats.centuries.length > 1}
      <h3>Po stoletích</h3>
      <table class="grid narrow">
        <thead><tr><th>Století narození</th><th class="num">Narozených</th><th class="num">Průměrná délka života</th></tr></thead>
        <tbody>
          {#each stats.centuries as c (c.label)}<tr><td>{c.label}</td><td class="num">{c.births}</td><td class="num">{years(c.avg_lifespan)}</td></tr>{/each}
        </tbody>
      </table>
    {/if}
    <p class="muted small">
      Statistiky počítají jen s osobami, které mají potřebné údaje vyplněné; data s neznámým dnem se počítají přibližně.
      {#if stats.ignored_old_living}
        {stats.ignored_old_living} osob bez údaje o úmrtí by bylo starších než 110 let, mezi žijící se nepočítají.
      {/if}
    </p>
  {:else if tab === "calendar" && stats}
    {#if stats.trivia.length}
      <ul class="trivia">{#each stats.trivia as t (t)}<li>{t}</li>{/each}</ul>
    {:else}
      <p class="muted">Zatím málo úplných dat narození, úmrtí a svateb.</p>
    {/if}
    <div class="charts">
      {@render bars(stats.months, MONTHS, 0, "Narození podle měsíců")}
      {@render bars(stats.months, MONTHS, 1, "Úmrtí podle měsíců")}
      {@render bars(stats.months, MONTHS, 2, "Svatby podle měsíců")}
      {@render bars(stats.weekdays, WEEKDAYS, 0, "Narození podle dnů")}
      {@render bars(stats.weekdays, WEEKDAYS, 1, "Úmrtí podle dnů")}
      {@render bars(stats.weekdays, WEEKDAYS, 2, "Svatby podle dnů")}
    </div>
    <p class="muted small">Počítají se jen přesná data (dny v týdnu jen u úplných dat).</p>
  {:else if tab === "names"}
    <div class="controls">
      <select bind:value={field} aria-label="Co počítat">
        {#each Object.entries(FIELD_LABELS) as [k, l] (k)}<option value={k}>{l}</option>{/each}
      </select>
      <select bind:value={sex} aria-label="Kdo">
        {#each Object.entries(SEX_LABELS) as [k, l] (k)}<option value={k}>{l}</option>{/each}
      </select>
      <select bind:value={limit} aria-label="Kolik zobrazit">
        <option value={10}>10 nejčastějších</option>
        <option value={30}>30 nejčastějších</option>
        <option value={100}>100 nejčastějších</option>
        <option value={0}>všechna</option>
      </select>
      {#if field === "given"}
        <label><input type="checkbox" bind:checked={splitGiven} /> více jmen počítat zvlášť</label>
      {:else}
        <label title="Nováková se započítá k Novák"><input type="checkbox" bind:checked={mergeFemale} /> spojit ženské tvary (-ová)</label>
      {/if}
    </div>
    {#if names}
      <p class="muted small">Osob se jménem: {names.total}, různých: {names.distinct}.</p>
      <table class="freq">
        <thead><tr><th>Jméno</th><th class="num">Počet</th><th></th><th class="num">Muži</th><th class="num">Ženy</th></tr></thead>
        <tbody>
          {#each shown as r (r.name)}
            <tr title="{r.name}: {r.count} ({percent(r.percent)})">
              <td>{r.name}</td>
              <td class="num">{r.count}</td>
              <td class="bar-cell"><span class="bar" style:width="{(r.count / maxCount) * 80}%"></span><span class="pct">{percent(r.percent)}</span></td>
              <td class="num muted">{r.men}</td>
              <td class="num muted">{r.women}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="muted">Počítám…</p>
    {/if}
  {/if}

  {#snippet footer()}
    <button onclick={exportText}>{tab === "names" ? "Uložit tabulku…" : "Uložit jako text…"}</button>
    <button onclick={() => exportPdf(false)}>Uložit PDF…</button>
    <button onclick={() => exportPdf(true)}>Tisk…</button>
    <button class="primary" onclick={onclose}>Zavřít</button>
  {/snippet}
</Modal>

<style>
  h3 { margin: 1rem 0 0.4rem; font-size: 0.95rem; }
  h4 { margin: 0 0 0.3rem; font-size: 0.85rem; font-weight: 600; }
  .tabs { display: flex; gap: 0.25rem; margin-bottom: 0.75rem; border-bottom: 1px solid var(--border); }
  .tabs button { border: none; border-bottom: 2px solid transparent; border-radius: 0; background: transparent; }
  .tabs button.active { border-bottom-color: var(--accent); font-weight: 600; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr)); gap: 0.5rem; margin-bottom: 0.75rem; }
  .tile { border: 1px solid var(--border); border-radius: 0.5rem; padding: 0.5rem 0.7rem; display: flex; flex-direction: column; }
  .tile strong { font-size: 1.4rem; font-variant-numeric: tabular-nums; }
  .tile span { font-size: 0.8rem; color: var(--muted); }
  table { border-collapse: collapse; width: 100%; }
  .grid th, .grid td { text-align: left; vertical-align: top; padding: 0.3rem 0.4rem; border-bottom: 1px solid var(--border); font-size: 0.88rem; }
  .grid tbody th { font-weight: 500; color: var(--muted); width: 13rem; }
  .grid.narrow { width: auto; }
  .num { text-align: right !important; font-variant-numeric: tabular-nums; }
  .person { border: none; background: transparent; padding: 0; color: var(--accent); text-align: left; }
  .person:hover { text-decoration: underline; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .error { color: #c0392b; }
  .trivia { margin: 0 0 0.75rem; padding-left: 1.2rem; }
  .charts { display: grid; grid-template-columns: repeat(auto-fill, minmax(14rem, 1fr)); gap: 1rem 1.5rem; }
  .bar-row { display: grid; grid-template-columns: 5.5rem 1fr 2rem; gap: 0.4rem; align-items: center; font-size: 0.8rem; height: 1.15rem; }
  .bar-label { color: var(--muted); }
  .bar-track { height: 0.7rem; }
  .bar { display: block; height: 100%; min-width: 0; background: var(--accent); border-radius: 0 4px 4px 0; }
  .bar-value { text-align: right; font-variant-numeric: tabular-nums; }
  .controls { display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; margin-bottom: 0.4rem; }
  .freq th, .freq td { padding: 0.2rem 0.4rem; border-bottom: 1px solid var(--border); font-size: 0.88rem; text-align: left; }
  .bar-cell { width: 45%; position: relative; }
  .bar-cell .bar { height: 0.7rem; display: inline-block; vertical-align: middle; }
  .pct { margin-left: 0.4rem; font-size: 0.75rem; color: var(--muted); }
</style>
