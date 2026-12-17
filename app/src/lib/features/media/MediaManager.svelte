<script lang="ts">
  // Všechny fotky, dokumenty a soubory rodokmenu: hledání, filtry (bez osoby,
  // chybějící soubory …), hromadná záměna části cest a uložení odkazovaných
  // souborů do rodokmenu.
  import { ask } from "@tauri-apps/plugin-dialog";
  import Modal from "$lib/Modal.svelte";
  import type { Edited } from "$lib/types";
  import type { FeatureProps } from "../types";
  import InsertMedia from "./InsertMedia.svelte";
  import MediaDetail from "./MediaDetail.svelte";
  import MediaThumb from "./MediaThumb.svelte";
  import {
    api,
    caption,
    errorText,
    KIND_LABELS,
    pickFiles,
    personsLabel,
    sizeLabel,
    type MediaItem,
    type NewMedia,
  } from "./api";

  let { app, onclose }: FeatureProps = $props();

  let all = $state<MediaItem[] | null>(null);
  let query = $state("");
  let filter = $state("all");
  let detail = $state<number | null>(null);
  let inserting = $state<string[] | null>(null);
  let replacing = $state<{ from: string; to: string } | null>(null);

  async function load() {
    try {
      all = await api.all();
    } catch (e) {
      app.error(errorText(e));
    }
  }
  $effect(() => {
    void app.version;
    load();
  });

  function fold(s: string): string {
    return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  }

  const FILTERS: Record<string, { label: string; test: (m: MediaItem) => boolean }> = {
    all: { label: "Vše", test: () => true },
    photo: { label: "Fotky", test: (m) => m.kind === "photo" },
    document: { label: "Dokumenty", test: (m) => m.kind === "document" },
    file: { label: "Další soubory", test: (m) => m.kind === "file" },
    portrait: { label: "Portréty", test: (m) => m.kind === "portrait" || m.portraits > 0 },
    unused: { label: "Bez osoby", test: (m) => m.persons === 0 && m.portraits === 0 },
    linked: { label: "Odkazované", test: (m) => !m.embedded },
    missing: { label: "Chybějící soubory", test: (m) => m.missing },
  };

  const list = $derived(
    (all ?? []).filter(
      (m) =>
        FILTERS[filter].test(m) &&
        (!query.trim() ||
          fold(`${m.title} ${m.year} ${m.comment} ${m.linked_path ?? ""}`).includes(fold(query.trim()))),
    ),
  );
  const counts = $derived(
    Object.fromEntries(Object.entries(FILTERS).map(([k, f]) => [k, (all ?? []).filter(f.test).length])),
  );
  const unused = $derived((all ?? []).filter(FILTERS.unused.test));
  const linkedOk = $derived((all ?? []).filter((m) => !m.embedded && !m.missing));

  async function run<T>(action: () => Promise<Edited<T>>): Promise<T | undefined> {
    try {
      const edited = await action();
      app.applyEdited(edited as Edited<unknown>);
      return edited.value;
    } catch (e) {
      app.error(errorText(e));
      return undefined;
    }
  }

  async function startInsert() {
    const paths = await pickFiles();
    if (paths.length) inserting = paths;
  }

  async function insert(files: NewMedia[]) {
    return (await run(() => api.add(null, files))) !== undefined;
  }

  async function replacePaths() {
    if (!replacing) return;
    const { from, to } = replacing;
    const n = await run(() => api.replacePaths(from, to));
    if (n === undefined) return;
    app.notify(n ? `Cesta změněna u ${n} souborů.` : "Žádná cesta nezačíná zadaným textem.");
    if (n) replacing = null;
  }

  async function embedAll() {
    const yes = await ask(
      `Uložit ${linkedOk.length} odkazovaných souborů přímo do rodokmenu? Rodokmen se zvětší, ale soubory pak nebudou záviset na disku.`,
      { title: "Uložit do rodokmenu", okLabel: "Uložit", cancelLabel: "Zrušit" },
    );
    if (!yes) return;
    const n = await run(() => api.embed(linkedOk.map((m) => m.id)));
    if (n !== undefined) app.notify(`Do rodokmenu uloženo ${n} souborů.`);
  }

  async function deleteUnused() {
    const yes = await ask(
      `Smazat ${unused.length} fotek a souborů, které nemá žádná osoba? Krok jde vrátit tlačítkem Zpět.`,
      { title: "Smazat nepoužívané", kind: "warning", okLabel: "Smazat", cancelLabel: "Ponechat" },
    );
    if (yes) await run(() => api.remove(unused.map((m) => m.id)));
  }

  /** Nabídne společný začátek cest chybějících souborů jako text k nahrazení. */
  function startReplace() {
    const missing = (all ?? []).filter((m) => m.missing && m.linked_path).map((m) => m.linked_path!);
    let prefix = missing[0] ?? "";
    for (const p of missing) while (prefix && !p.startsWith(prefix)) prefix = prefix.slice(0, -1);
    prefix = prefix.replace(/[^\\/]*$/, "").replace(/[\\/]$/, "");
    replacing = { from: prefix, to: "" };
  }
</script>

{#if detail !== null}
  <MediaDetail
    id={detail}
    ids={list.map((m) => m.id)}
    people={app.people}
    onchanged={(e) => app.applyEdited(e)}
    onerror={(m) => app.error(m)}
    onselect={(id) => {
      app.go(id);
      onclose();
    }}
    onclose={() => (detail = null)}
  />
{:else if inserting}
  <InsertMedia paths={inserting} oninsert={insert} onclose={() => (inserting = null)} />
{:else}
  <Modal title="Fotky a soubory v rodokmenu" {onclose} wide>
    <div class="toolbar">
      <!-- svelte-ignore a11y_autofocus -->
      <input type="search" bind:value={query} placeholder="Hledat název, rok, komentář, cestu…" autofocus />
      <button onclick={startInsert}>Vložit soubory…</button>
    </div>
    <div class="filters" role="tablist">
      {#each Object.entries(FILTERS) as [key, f]}
        {#if key === "all" || counts[key]}
          <button role="tab" class:on={filter === key} aria-selected={filter === key} onclick={() => (filter = key)}>
            {f.label} <span class="muted">{counts[key]}</span>
          </button>
        {/if}
      {/each}
    </div>

    {#if filter === "missing" || filter === "linked"}
      <div class="tools">
        {#if replacing}
          <label>Nahradit začátek cesty <input bind:value={replacing.from} /></label>
          <label>za <input bind:value={replacing.to} placeholder="např. /Users/jan/Rodokmen" /></label>
          <button class="primary" onclick={replacePaths} disabled={!replacing.from}>Nahradit</button>
          <button onclick={() => (replacing = null)}>Zrušit</button>
        {:else}
          <button onclick={startReplace}>Hromadná záměna cest…</button>
          {#if linkedOk.length}<button onclick={embedAll}>Uložit odkazované do rodokmenu ({linkedOk.length})</button>{/if}
        {/if}
      </div>
    {:else if filter === "unused" && unused.length}
      <div class="tools"><button class="danger" onclick={deleteUnused}>Smazat všechny bez osoby ({unused.length})</button></div>
    {/if}

    {#if all === null}
      <p class="muted">Načítám…</p>
    {:else if !list.length}
      <p class="muted">{all.length ? "Nic nevyhovuje." : "V rodokmenu zatím nejsou žádné fotky ani soubory."}</p>
    {:else}
      <table>
        <tbody>
          {#each list as m (m.id)}
            <tr onclick={() => (detail = m.id)} class:missing={m.missing}>
              <td class="thumb"><MediaThumb item={m} /></td>
              <td>
                <div>{caption(m)}</div>
                {#if m.linked_path}<div class="muted small path" title={m.linked_path}>{m.linked_path}</div>{/if}
              </td>
              <td class="muted small">{KIND_LABELS[m.kind] ?? m.kind}</td>
              <td class="muted small">{m.file_type.toUpperCase()} {sizeLabel(m.size)}</td>
              <td class="small">
                {m.persons ? personsLabel(m.persons) : m.portraits ? "" : "bez osoby"}
                {#if m.portraits}<span class="muted">{m.persons ? ", " : ""}portrét</span>{/if}
              </td>
              <td class="small">{m.missing ? "chybí" : m.embedded ? "" : "odkaz"}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#snippet footer()}
      <span class="muted small">Kliknutím otevřete detail; šipkami ← → listujete.</span>
      <span style="flex: 1"></span>
      <button onclick={onclose}>Zavřít</button>
    {/snippet}
  </Modal>
{/if}

<style>
  .toolbar { display: flex; gap: 0.5rem; margin-bottom: 0.6rem; }
  .toolbar input { flex: 1; }
  .filters { display: flex; flex-wrap: wrap; gap: 0.3rem; margin-bottom: 0.6rem; }
  .filters button { font-size: 0.8rem; padding: 0.2rem 0.55rem; border-radius: 1rem; }
  .filters button.on { border-color: var(--accent); color: var(--accent); }
  .tools { display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; margin-bottom: 0.6rem; }
  .tools label { display: flex; gap: 0.3rem; align-items: center; font-size: 0.85rem; }
  .tools input { width: 16rem; }
  table { width: 100%; border-collapse: collapse; }
  tr { cursor: pointer; border-bottom: 1px solid var(--border); }
  tr:hover { background: color-mix(in srgb, var(--accent) 6%, transparent); }
  tr.missing td:last-child { color: #c0392b; }
  td { padding: 0.3rem 0.4rem; vertical-align: middle; }
  td.thumb { width: 3.5rem; height: 2.6rem; padding: 0.2rem; }
  td.thumb :global(img), td.thumb :global(.icon) { border-radius: 0.2rem; height: 2.6rem; }
  .path { max-width: 22rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; }
  .danger { color: #c0392b; }
</style>
