<script lang="ts">
  // Výročí narození, úmrtí a svatby pro zvolený den či měsíc, nejbližší výročí,
  // kalendář výročí do PDF a .ics a připomenutí po otevření rodokmenu.
  import { invoke } from "@tauri-apps/api/core";
  import { save } from "@tauri-apps/plugin-dialog";
  import Modal from "$lib/Modal.svelte";
  import type { FeatureProps } from "../types";
  import {
    dayMonth,
    errorText,
    FILTER_LABELS,
    fromIso,
    loadSettings,
    MONTHS,
    printPdf,
    savePdf,
    saveSettings,
    toIso,
    today,
    WEDDING_NAMES,
    weekday,
    whenText,
    type Anniversary,
    type AnniversaryFilter,
    type Block,
    type PdfDocument,
    type Ymd,
  } from "./calendar";
  import { reminder } from "./state";

  let { app, onclose }: FeatureProps = $props();

  let settings = $state(loadSettings());
  $effect(() => saveSettings($state.snapshot(settings)));

  // Připomenutí po otevření rodokmenu, nebo celé okno výročí.
  let remindList = $state<Anniversary[] | null>(reminder.list);
  reminder.list = null;
  let tab = $state<"list" | "calendar" | "weddings">("list");

  let date = $state(toIso(today()));
  let scope = $state<"day" | "month" | "upcoming">("month");
  let upcomingDays = $state(30);
  let list = $state<Anniversary[] | null>(null);
  let error = $state("");

  $effect(() => {
    if (remindList) return;
    const d = fromIso(date);
    const filter = $state.snapshot(settings.filter);
    const s = scope;
    const days = upcomingDays;
    void app.version;
    if (!d) return;
    list = null;
    const req =
      s === "upcoming"
        ? invoke<Anniversary[]>("calendar_upcoming", { today: d, days, filter })
        : invoke<Anniversary[]>("calendar_anniversaries", { date: d, scope: s, filter });
    req.then((l) => (list = l)).catch((e) => (error = errorText(e)));
  });

  function shift(step: number) {
    const d = fromIso(date);
    if (!d) return;
    const js = new Date(d.year, d.month - 1, d.day);
    js.setFullYear(d.year);
    if (scope === "month") js.setMonth(js.getMonth() + step, 1);
    else js.setDate(js.getDate() + step);
    date = toIso({ year: js.getFullYear(), month: js.getMonth() + 1, day: js.getDate() });
  }

  function go(id: number) {
    app.go(id);
    onclose();
  }

  const selectedDate = $derived(fromIso(date));
  const heading = $derived.by(() => {
    const d = selectedDate;
    if (!d) return "";
    if (scope === "month") return `${MONTHS[d.month - 1]} ${d.year}`;
    if (scope === "upcoming") return `od ${d.day}. ${d.month}. ${d.year} na ${upcomingDays} dní`;
    return `${weekday(d)} ${d.day}. ${d.month}. ${d.year}`;
  });

  // ── Kalendář ──
  const now = today();
  let year = $state(now.month === 12 ? now.year + 1 : now.year);
  let pagePerMonth = $state(true);
  let remindIcs = $state(false);
  let working = $state(false);

  async function calendarDoc(): Promise<PdfDocument> {
    const all = await invoke<Anniversary[]>("calendar_anniversaries", {
      date: { year, month: 1, day: 1 },
      scope: "year",
      filter: $state.snapshot(settings.calendarFilter),
    });
    const blocks: Block[] = [];
    for (let m = 1; m <= 12; m++) {
      const items = all.filter((a) => a.month === m && a.on);
      if (m > 1 && pagePerMonth) blocks.push({ type: "page_break" });
      blocks.push({ type: "heading", text: `${MONTHS[m - 1][0].toUpperCase()}${MONTHS[m - 1].slice(1)} ${year}` });
      if (!items.length) {
        blocks.push({ type: "note", text: "Žádná výročí." });
        continue;
      }
      blocks.push({
        type: "table",
        columns: [
          { title: "Den", width: 1.1 },
          { title: "Kdo", width: 3.2 },
          { title: "Výročí", width: 3 },
        ],
        rows: items.map((a) => {
          const on = a.on as Ymd;
          return [
            `${on.day}. ${on.month}. ${weekday(on).slice(0, 2)}`,
            a.persons.map((p) => p.name).join(" a ") + (a.living ? "" : " †"),
            `${a.label}${a.round ? " *" : ""}${a.approximate ? " (přibližně)" : ""}`,
          ];
        }),
      });
    }
    blocks.push({ type: "note", text: "* kulaté výročí, † zesnulí" });
    return {
      title: `Kalendář výročí ${year}`,
      subtitle: app.tree?.name ?? "",
      blocks,
    };
  }

  async function calendarPdf(print: boolean) {
    working = true;
    try {
      const doc = await calendarDoc();
      if (print) await printPdf(app, doc);
      else await savePdf(app, doc, `Kalendář výročí ${year}`);
    } catch (e) {
      error = errorText(e);
    } finally {
      working = false;
    }
  }

  async function calendarIcs() {
    const path = await save({
      defaultPath: `Výročí – ${app.tree?.name ?? "rodokmen"}.ics`,
      filters: [{ name: "Kalendář (iCalendar)", extensions: ["ics"] }],
    });
    if (!path) return;
    try {
      const n = await invoke<number>("calendar_save_ics", {
        path,
        options: {
          filter: $state.snapshot(settings.calendarFilter),
          from_year: now.year,
          remind_days: remindIcs ? 1 : null,
          name: `Výročí – ${app.tree?.name ?? "rodokmen"}`,
        },
      });
      app.notify(`Kalendář je uložený (${n} výročí).`);
    } catch (e) {
      error = errorText(e);
    }
  }

  function toggle(filter: AnniversaryFilter, key: keyof AnniversaryFilter) {
    filter[key] = !filter[key];
  }
</script>

{#snippet item(a: Anniversary, showDay: boolean)}
  <li class:round={a.round} class={a.kind}>
    <span class="when">
      {#if a.days_until !== null}{whenText(a.days_until)}{#if a.on}<small>{a.on.day}. {a.on.month}.</small>{/if}
      {:else if showDay}{a.day ? `${a.day}.` : "?"}{/if}
    </span>
    <span class="who">
      {#each a.persons as p, i (p.id)}{#if i > 0}<span class="muted"> a </span>{/if}<button class="person" onclick={() => go(p.id)}>{p.name}</button>{/each}
      {#if !a.living}<span class="muted" title="zesnulí"> †</span>{/if}
    </span>
    <span class="what">
      {a.label}{#if a.round}<span class="badge" title="kulaté výročí">kulaté</span>{/if}
      <small class="muted">{a.date}{a.approximate ? " (přibližně)" : ""}{a.divorced ? ", rozvedeni" : ""}</small>
    </span>
  </li>
{/snippet}

{#snippet remindSetting()}
  <label class="remind">
    <input type="checkbox" bind:checked={settings.remind} />
    Po otevření rodokmenu připomenout výročí na
    <select bind:value={settings.remindDays} disabled={!settings.remind}>
      <option value={0}>dnešek</option>
      <option value={3}>3 dny</option>
      <option value={7}>týden</option>
      <option value={14}>14 dní</option>
      <option value={31}>měsíc</option>
    </select>
  </label>
{/snippet}

{#if remindList}
  <Modal title="Výročí" {onclose}>
    {@const todays = remindList.filter((a) => a.days_until === 0)}
    {@const later = remindList.filter((a) => (a.days_until ?? 0) > 0)}
    {#if todays.length}
      <h3>Dnes</h3>
      <ul class="list">{#each todays as a (a.label + a.persons[0]?.id)}{@render item(a, false)}{/each}</ul>
    {/if}
    {#if later.length}
      <h3>{todays.length ? "Brzy" : "Nejbližší výročí"}</h3>
      <ul class="list">{#each later as a (a.label + a.persons[0]?.id + a.days_until)}{@render item(a, false)}{/each}</ul>
    {/if}
    {#snippet footer()}
      <div class="footer-left">{@render remindSetting()}</div>
      <button onclick={() => (remindList = null)}>Všechna výročí…</button>
      <button class="primary" onclick={onclose}>Zavřít</button>
    {/snippet}
  </Modal>
{:else}
  <Modal title="Výročí a kalendář" {onclose} wide>
    <div class="tabs" role="tablist">
      <button role="tab" class:active={tab === "list"} onclick={() => (tab = "list")}>Výročí</button>
      <button role="tab" class:active={tab === "calendar"} onclick={() => (tab = "calendar")}>Kalendář do PDF a .ics</button>
      <button role="tab" class:active={tab === "weddings"} onclick={() => (tab = "weddings")}>Názvy svateb</button>
    </div>
    {#if error}<p class="error">{error}</p>{/if}

    {#if tab === "list"}
      <div class="controls">
        <select bind:value={scope} aria-label="Rozsah">
          <option value="day">Vybraný den</option>
          <option value="month">Vybraný měsíc</option>
          <option value="upcoming">Nejbližší dny</option>
        </select>
        {#if scope !== "upcoming"}<button onclick={() => shift(-1)} title="Předchozí" aria-label="Předchozí">‹</button>{/if}
        <input type="date" bind:value={date} aria-label="Datum" />
        {#if scope !== "upcoming"}<button onclick={() => shift(1)} title="Další" aria-label="Další">›</button>{/if}
        {#if scope === "upcoming"}
          <select bind:value={upcomingDays} aria-label="Počet dní">
            <option value={7}>týden</option>
            <option value={30}>30 dní</option>
            <option value={90}>3 měsíce</option>
            <option value={365}>rok</option>
          </select>
        {/if}
        <button onclick={() => (date = toIso(today()))}>Dnes</button>
      </div>
      <details class="filter">
        <summary>Která výročí</summary>
        {#each FILTER_LABELS as [key, label] (key)}
          <label><input type="checkbox" checked={settings.filter[key]} onchange={() => toggle(settings.filter, key)} /> {label}</label>
        {/each}
      </details>
      <h3 class="heading">{heading}</h3>
      {#if list === null}
        <p class="muted">Načítám…</p>
      {:else if !list.length}
        <p class="muted">Žádná výročí.</p>
      {:else}
        <ul class="list">
          {#each list as a, i (i)}{@render item(a, scope === "month")}{/each}
        </ul>
        <p class="muted small">{list.length} výročí</p>
      {/if}
      <div class="settings">{@render remindSetting()}</div>
    {:else if tab === "calendar"}
      <p>
        Kalendář výročí na celý rok k tisku nebo do kalendáře v telefonu či počítači (Google, Apple, Outlook).
        Zahrnou se výročí se známým dnem.
      </p>
      <fieldset>
        <legend>Která výročí zahrnout</legend>
        {#each FILTER_LABELS as [key, label] (key)}
          <label><input type="checkbox" checked={settings.calendarFilter[key]} onchange={() => toggle(settings.calendarFilter, key)} /> {label}</label>
        {/each}
      </fieldset>
      <fieldset>
        <legend>Kalendář do PDF</legend>
        <label>Rok <input type="number" bind:value={year} min="1" max="9999" class="year" /></label>
        <label><input type="checkbox" bind:checked={pagePerMonth} /> každý měsíc na samostatné stránce</label>
        <div class="row">
          <button onclick={() => calendarPdf(false)} disabled={working}>Uložit PDF…</button>
          <button onclick={() => calendarPdf(true)} disabled={working}>Tisk…</button>
        </div>
      </fieldset>
      <fieldset>
        <legend>Kalendář pro kalendářové aplikace (.ics)</legend>
        <p class="small muted">
          Soubor otevřete nebo importujte v kalendáři; výročí se v něm budou opakovat každý rok.
        </p>
        <label><input type="checkbox" bind:checked={remindIcs} /> upozornit den předem</label>
        <div class="row"><button onclick={calendarIcs}>Uložit .ics…</button></div>
      </fieldset>
    {:else}
      <p class="muted small">Lidové názvy výročí svatby, které se ukazují u výročí.</p>
      <table class="weddings">
        <tbody>
          {#each WEDDING_NAMES as [years, name] (years)}
            <tr><td class="num">{years}.</td><td>{name} svatba</td></tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#snippet footer()}
      <button class="primary" onclick={onclose}>Zavřít</button>
    {/snippet}
  </Modal>
{/if}

<style>
  h3 { margin: 0.6rem 0 0.3rem; font-size: 0.95rem; }
  .heading::first-letter { text-transform: uppercase; }
  .tabs { display: flex; gap: 0.25rem; margin-bottom: 0.75rem; border-bottom: 1px solid var(--border); }
  .tabs button { border: none; border-bottom: 2px solid transparent; border-radius: 0; background: transparent; }
  .tabs button.active { border-bottom-color: var(--accent); font-weight: 600; }
  .controls { display: flex; flex-wrap: wrap; gap: 0.35rem; align-items: center; }
  .filter { margin: 0.5rem 0; }
  .filter label, fieldset label { display: block; margin: 0.15rem 0; }
  .filter summary { cursor: pointer; color: var(--muted); }
  .list { list-style: none; margin: 0; padding: 0; }
  .list li {
    display: grid; grid-template-columns: 4.5rem 1fr 1fr; gap: 0.5rem; align-items: baseline;
    padding: 0.35rem 0.25rem; border-bottom: 1px solid var(--border);
  }
  .list li.round .what { font-weight: 600; }
  .when { color: var(--muted); font-variant-numeric: tabular-nums; }
  .when small { display: block; font-size: 0.75rem; }
  .what small { display: block; font-weight: normal; }
  .person { border: none; background: transparent; padding: 0; color: var(--accent); text-align: left; }
  .person:hover { text-decoration: underline; }
  .badge {
    margin-left: 0.4rem; font-size: 0.7rem; padding: 0.05rem 0.35rem; border-radius: 0.3rem;
    background: color-mix(in srgb, var(--accent) 15%, transparent); font-weight: 500;
  }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .error { color: #c0392b; }
  .settings { margin-top: 0.75rem; padding-top: 0.5rem; border-top: 1px solid var(--border); }
  .remind { font-size: 0.85rem; }
  .footer-left { flex: 1; display: flex; align-items: center; }
  fieldset { border: 1px solid var(--border); border-radius: 0.4rem; margin: 0.6rem 0; padding: 0.4rem 0.75rem 0.6rem; }
  legend { color: var(--muted); font-size: 0.85rem; }
  .row { display: flex; gap: 0.4rem; margin-top: 0.4rem; }
  .year { width: 6rem; }
  .weddings td { padding: 0.15rem 0.5rem; }
  .num { text-align: right; font-variant-numeric: tabular-nums; }
</style>
