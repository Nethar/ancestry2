<script lang="ts">
  // Export rodokmenu jako webové stránky (náhrada programu Ancestry2HTML).
  // Nastavení se pamatuje pro každý rodokmen zvlášť.
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import Modal from "$lib/Modal.svelte";
  import PersonPicker from "$lib/PersonPicker.svelte";
  import type { FeatureProps } from "../types";
  import GroupFilter from "./GroupFilter.svelte";
  import {
    count, emptySelection, loadSettings, safeFileName, saveSettings,
    type Hide, type SiteOptions, type SiteSummary, type WebExportChoices, type WebExportResult,
  } from "./types";

  let { app, onclose }: FeatureProps = $props();

  // nastavení se načte jednou při otevření okna (podle rodokmenu a vybrané osoby v tu chvíli)
  const start = untrack(() => ({
    key: `ancestry.webExport.${app.tree?.path ?? app.tree?.name ?? ""}`,
    name: app.tree?.name ?? "",
    selected: app.selected,
    ids: new Set(app.people.map((p) => p.id)),
  }));
  const KEY = start.key;
  const defaults: SiteOptions = {
    title: start.name ? `Rodokmen – ${start.name}` : "Rodokmen",
    intro: "",
    author: "",
    theme: "classic",
    selection: emptySelection(),
    privacy: { rules: [], omit_living: false },
    assume_dead_after_100: true,
    main_person: start.selected,
    maps: "mapy_cz",
    sections: { hierarchy: true, table: true, places: true, statistics: true, photos: true, documents: true, files: true, tree: true },
    person_tree: true,
    birth_surnames: false,
  };
  const options = $state<SiteOptions>(loadSettings(KEY, defaults));
  if (options.main_person !== null && !start.ids.has(options.main_person)) {
    options.main_person = start.selected;
  }

  let choices = $state<WebExportChoices | null>(null);
  let summary = $state<SiteSummary | null>(null);
  let error = $state("");
  let busy = $state("");
  let done = $state<WebExportResult | null>(null);
  let pickMain = $state(false);

  invoke<WebExportChoices>("web_export_choices").then((c) => {
    choices = c;
    // bez uloženého nastavení: profil „pro známé“ (skryté kontakty)
    if (!options.privacy.rules.length) options.privacy = structuredClone(c.profiles[1].privacy);
  });

  /** Který profil odpovídá pravidlům (null = vlastní nastavení). */
  const profile = $derived.by(() => {
    if (!choices) return null;
    const rule = (f: string, p = options.privacy) => p.rules.find((r) => r.field === f)?.hide ?? "never";
    return choices.profiles.find((p) => choices!.fields.every((f) => rule(f.id) === rule(f.id, p.privacy)))?.id ?? null;
  });

  function setProfile(id: string) {
    const p = choices?.profiles.find((x) => x.id === id);
    if (p) options.privacy = { ...$state.snapshot(p.privacy), omit_living: options.privacy.omit_living };
  }

  function hideOf(field: string): Hide {
    return options.privacy.rules.find((r) => r.field === field)?.hide ?? "never";
  }
  function setHide(field: string, hide: Hide) {
    options.privacy.rules = [...options.privacy.rules.filter((r) => r.field !== field), { field, hide }];
  }

  const mainName = $derived.by(() => {
    const p = app.people.find((x) => x.id === options.main_person);
    return p ? [p.given, p.surname || p.birth_surname].filter(Boolean).join(" ") || "(bez jména)" : "";
  });

  // souhrn se obnoví po každé změně nastavení
  $effect(() => {
    const o = $state.snapshot(options);
    void app.version;
    const t = setTimeout(() => {
      invoke<SiteSummary>("web_export_summary", { options: o })
        .then((s) => (summary = s))
        .catch((e) => (error = e?.message ?? String(e)));
    }, 250);
    return () => clearTimeout(t);
  });

  async function run(label: string, f: () => Promise<void>) {
    error = "";
    busy = label;
    try {
      await f();
      saveSettings(KEY, $state.snapshot(options));
    } catch (e: any) {
      error = e?.message ?? String(e);
    } finally {
      busy = "";
    }
  }

  const preview = () => run("Připravuji náhled…", () => invoke("web_export_preview", { options: $state.snapshot(options) }));

  const toFolder = async () => {
    const path = await open({ directory: true, title: "Složka pro webové stránky" });
    if (typeof path !== "string") return;
    await run("Ukládám…", async () => {
      done = await invoke<WebExportResult>("web_export_save", { options: $state.snapshot(options), path, zip: false });
    });
  };

  const toZip = async () => {
    const path = await save({
      defaultPath: `${safeFileName(app.tree?.name ?? "", "web")}-web.zip`,
      filters: [{ name: "Archiv ZIP", extensions: ["zip"] }],
    });
    if (!path) return;
    await run("Ukládám…", async () => {
      done = await invoke<WebExportResult>("web_export_save", { options: $state.snapshot(options), path, zip: true });
    });
  };

  const SECTIONS: [keyof SiteOptions["sections"], string][] = [
    ["hierarchy", "Rody (potomci po generacích)"],
    ["table", "Tabulka osob"],
    ["tree", "Interaktivní strom"],
    ["places", "Místa s odkazy do map"],
    ["statistics", "Statistika"],
    ["photos", "Fotografie"],
    ["documents", "Dokumenty"],
    ["files", "Soubory a doklady"],
  ];
</script>

<Modal title="Webové stránky" {onclose} wide>
  {#if done}
    <div class="done">
      <p><strong>Web je uložený.</strong> Obsahuje {count(done.people, "osobu", "osoby", "osob")}{done.media ? ` a ${count(done.media, "soubor", "soubory", "souborů")} (fotografie a dokumenty)` : ""}.</p>
      {#if done.index}
        <p class="note">Stránky fungují i bez internetu. Na web je stačí nahrát celé složkou, třeba přes FTP.</p>
      {:else}
        <p class="note">Archiv ZIP stačí rozbalit na webovém hostingu nebo v počítači a otevřít soubor index.html.</p>
      {/if}
    </div>
  {:else}
    <div class="layout">
      <div class="col">
        <label>Nadpis webu <input bind:value={options.title} /></label>
        <label>Úvodní text <textarea rows="3" bind:value={options.intro} placeholder="Krátké představení rodu, odkud rodina pochází …"></textarea></label>
        <label>Autor (v patičce) <input bind:value={options.author} placeholder="nepovinné" /></label>

        <div class="row">
          <label>Vzhled
            <select bind:value={options.theme}>
              {#each choices?.themes ?? [] as t (t.id)}<option value={t.id}>{t.label}</option>{/each}
            </select>
          </label>
          <label>Odkazy do map
            <select bind:value={options.maps}>
              <option value="mapy_cz">Mapy.com (Seznam)</option>
              <option value="google">Google Mapy</option>
              <option value="open_street_map">OpenStreetMap</option>
              <option value="none">bez odkazů</option>
            </select>
          </label>
        </div>
        <div class="swatches" aria-hidden="true">
          {#each choices?.themes ?? [] as t (t.id)}
            <button class="swatch {t.id}" class:on={options.theme === t.id} title={t.label} onclick={() => (options.theme = t.id)}><span></span>{t.label}</button>
          {/each}
        </div>

        <div class="main-person">
          <span class="lbl">Hlavní osoba</span>
          <span>{mainName || "nevybraná"}</span>
          <button class="link" onclick={() => (pickMain = !pickMain)}>{pickMain ? "hotovo" : "změnit"}</button>
          {#if options.main_person !== null}<button class="link" onclick={() => (options.main_person = null)}>zrušit</button>{/if}
        </div>
        {#if pickMain}<PersonPicker people={app.people} bind:selected={options.main_person} />{/if}
        <p class="hint">Od hlavní osoby začíná strom a seznam rodů. Bez ní se rody seřadí podle počtu potomků.</p>

        <fieldset>
          <legend>Části webu</legend>
          {#each SECTIONS as [key, label] (key)}
            <label class="check"><input type="checkbox" bind:checked={options.sections[key]} /> {label}</label>
          {/each}
          <label class="check"><input type="checkbox" bind:checked={options.person_tree} /> Předci na stránce osoby (tři generace)</label>
          <label class="check"><input type="checkbox" bind:checked={options.birth_surnames} /> V seznamech řadit podle rodného příjmení</label>
        </fieldset>
        <GroupFilter bind:selection={options.selection} />
      </div>

      <div class="col">
        <fieldset class="privacy">
          <legend>Ochrana soukromí</legend>
          <label>Profil
            <select value={profile ?? ""} onchange={(e) => setProfile(e.currentTarget.value)}>
              {#each choices?.profiles ?? [] as p (p.id)}<option value={p.id}>{p.label}</option>{/each}
              {#if profile === null}<option value="">Vlastní nastavení</option>{/if}
            </select>
          </label>
          <table>
            <thead><tr><th>Skrýt údaj</th><th>nikdy</th><th>u žijících</th><th>vždy</th></tr></thead>
            <tbody>
              {#each choices?.fields ?? [] as f (f.id)}
                <tr>
                  <td>{f.label}</td>
                  {#each ["never", "living", "always"] as const as h (h)}
                    <td><input type="radio" name={`hide-${f.id}`} aria-label={`${f.label}: ${h}`} checked={hideOf(f.id) === h} onchange={() => setHide(f.id, h)} /></td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
          <label class="check"><input type="checkbox" bind:checked={options.privacy.omit_living} /> Žijící osoby na web vůbec nedávat</label>
          <label class="check"><input type="checkbox" bind:checked={options.assume_dead_after_100} /> Osoby narozené před více než 100 lety brát jako zemřelé</label>
        </fieldset>
      </div>
    </div>
  {/if}

  {#if summary && !done}
    <p class="summary">Web bude mít {count(summary.people, "osobu", "osoby", "osob")}{summary.living ? ` (z toho ${summary.living} žijících)` : ""}, {count(summary.pages, "stránku", "stránky", "stránek")}{summary.media ? ` a ${count(summary.media, "fotografii nebo dokument", "fotografie a dokumenty", "fotografií a dokumentů")}` : ""}.</p>
  {/if}
  {#if error}<p class="error">{error}</p>{/if}

  {#snippet footer()}
    {#if done}
      {#if done.index}<button onclick={() => invoke("web_export_open", { path: done!.index })}>Otevřít v prohlížeči</button>{/if}
      <button class="primary" onclick={onclose}>Hotovo</button>
    {:else}
      <button onclick={preview} disabled={!!busy}>Náhled v prohlížeči</button>
      <button onclick={toZip} disabled={!!busy}>Uložit jako ZIP…</button>
      <button class="primary" onclick={toFolder} disabled={!!busy}>{busy || "Uložit do složky…"}</button>
    {/if}
  {/snippet}
</Modal>

<style>
  .layout { display: grid; grid-template-columns: 1fr 1fr; gap: 1.2rem; }
  .col { display: flex; flex-direction: column; gap: 0.7rem; min-width: 0; }
  label { display: flex; flex-direction: column; gap: 0.2rem; font-size: 0.85rem; color: var(--muted); }
  label input:not([type]), textarea { font-size: 0.95rem; }
  textarea { resize: vertical; font: inherit; }
  label.check { flex-direction: row; align-items: center; gap: 0.45rem; color: inherit; font-size: 0.9rem; }
  .row { display: flex; gap: 0.8rem; flex-wrap: wrap; }
  .row label { flex: 1; }
  fieldset { border: 1px solid var(--border); border-radius: 0.5rem; padding: 0.4rem 0.75rem 0.6rem; display: flex; flex-direction: column; gap: 0.3rem; }
  legend { font-size: 0.85rem; color: var(--muted); padding: 0 0.3rem; }
  .privacy table { border-collapse: collapse; font-size: 0.85rem; margin: 0.3rem 0; }
  .privacy th { font-weight: normal; color: var(--muted); font-size: 0.78rem; padding: 0 0.4rem; text-align: center; }
  .privacy th:first-child { text-align: left; padding-left: 0; }
  .privacy td { padding: 0.05rem 0.4rem; }
  .privacy td:first-child { padding-left: 0; }
  .privacy td:not(:first-child) { text-align: center; }
  .main-person { display: flex; gap: 0.6rem; align-items: baseline; flex-wrap: wrap; font-size: 0.95rem; }
  .lbl { font-size: 0.85rem; color: var(--muted); }
  .hint, .note { margin: 0; font-size: 0.8rem; color: var(--muted); }
  .swatches { display: flex; gap: 0.4rem; flex-wrap: wrap; }
  .swatch { display: inline-flex; align-items: center; gap: 0.35rem; font-size: 0.78rem; padding: 0.15rem 0.5rem 0.15rem 0.2rem; border-radius: 1rem; }
  .swatch.on { outline: 2px solid var(--accent); }
  .swatch span { width: 1rem; height: 1rem; border-radius: 50%; border: 1px solid rgb(0 0 0 / 0.15); }
  .swatch.classic span { background: linear-gradient(135deg, #1f3550 50%, #2f6fb3 50%); }
  .swatch.garden span { background: linear-gradient(135deg, #2f5a2b 50%, #3f7d3a 50%); }
  .swatch.chronicle span { background: linear-gradient(135deg, #4a3620 50%, #f4ecdc 50%); }
  .swatch.brick span { background: linear-gradient(135deg, #7d2f1f 50%, #a8432b 50%); }
  .swatch.night span { background: linear-gradient(135deg, #101318 50%, #e0b04a 50%); }
  .summary { margin: 0.8rem 0 0; font-size: 0.9rem; }
  .done p { margin: 0 0 0.6rem; }
  .error { margin: 0.5rem 0 0; color: #c0392b; }
  @media (max-width: 46rem) { .layout { grid-template-columns: 1fr; } }
</style>
