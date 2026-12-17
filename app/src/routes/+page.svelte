<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { onMount } from "svelte";
  import PersonCardView from "$lib/PersonCardView.svelte";
  import { lifespan } from "$lib/labels";
  import type { AppInfo, PersonCard, PersonSummary, TreeOverview, UiError } from "$lib/types";

  let info = $state<AppInfo | null>(null);
  let tree = $state<TreeOverview | null>(null);
  let error = $state("");
  let busy = $state(false);
  let query = $state("");
  let selected = $state<number | null>(null);
  let card = $state<PersonCard | null>(null);
  let showInfo = $state(false);
  // Historie procházení pro tlačítka Zpět a Vpřed.
  let history = $state<number[]>([]);
  let historyPos = $state(-1);

  // Rodokmen chráněný heslem
  let passwordFor = $state<string | null>(null);
  let password = $state("");
  let passwordError = $state("");

  onMount(async () => {
    info = await invoke<AppInfo>("app_info").catch(() => null);
  });

  function fold(s: string): string {
    return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  }

  function fullName(p: PersonSummary): string {
    return [p.surname || p.birth_surname, p.given].filter(Boolean).join(" ") || "(bez jména)";
  }


  let filtered = $derived.by(() => {
    if (!tree) return [];
    const q = fold(query.trim());
    if (!q) return tree.people;
    return tree.people.filter((p) =>
      fold(`${p.given} ${p.surname} ${p.birth_surname} ${p.birth ?? ""}`).includes(q),
    );
  });

  async function showPerson(id: number | null) {
    selected = id;
    card = id === null ? null : await invoke<PersonCard | null>("person_card", { id }).catch((e) => {
      error = (e as UiError).message ?? String(e);
      return null;
    });
    document.querySelector(".detail")?.scrollTo({ top: 0 });
  }

  /** Přejde na osobu a zapíše ji do historie. */
  function go(id: number) {
    if (id === selected) return;
    history = [...history.slice(0, historyPos + 1), id];
    historyPos = history.length - 1;
    showPerson(id);
  }

  function back() {
    if (historyPos > 0) showPerson(history[--historyPos]);
  }

  function forward() {
    if (historyPos < history.length - 1) showPerson(history[++historyPos]);
  }

  function onKey(e: KeyboardEvent) {
    if (!e.altKey || !tree) return;
    if (e.key === "ArrowLeft") back();
    else if (e.key === "ArrowRight") forward();
    else return;
    e.preventDefault();
  }

  async function load(path: string, pw: string | null) {
    busy = true;
    error = "";
    try {
      tree = await invoke<TreeOverview>("open_tree", { path, password: pw });
      history = [];
      historyPos = -1;
      selected = null;
      showInfo = false;
      const first = tree.active_person ?? tree.people[0]?.id ?? null;
      if (first !== null) go(first);
      else card = null;
      query = "";
      passwordFor = null;
      password = "";
      passwordError = "";
    } catch (e) {
      const err = e as UiError;
      if (err.code === "password_required" || err.code === "wrong_password") {
        passwordFor = path;
        passwordError = err.code === "wrong_password" ? "Heslo není správné." : "";
      } else {
        error = err.message ?? String(e);
      }
    } finally {
      busy = false;
    }
  }

  async function openTree() {
    const path = await open({
      multiple: false,
      directory: false,
      filters: [
        { name: "Rodokmeny Ancestry", extensions: ["ancestry", "rodz", "rodx", "rod"] },
        { name: "Všechny soubory", extensions: ["*"] },
      ],
    });
    if (typeof path === "string") await load(path, null);
  }

  async function saveAs() {
    if (!tree) return;
    const path = await save({
      defaultPath: `${tree.name}.ancestry`,
      filters: [{ name: "Rodokmen Ancestry 2", extensions: ["ancestry"] }],
    });
    if (!path) return;
    busy = true;
    error = "";
    try {
      const report = tree.report;
      tree = { ...(await invoke<TreeOverview>("save_tree_as", { path })), report };
    } catch (e) {
      error = (e as UiError).message ?? String(e);
    } finally {
      busy = false;
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="app">
  <header>
    <strong class="brand">Ancestry 2</strong>
    <button onclick={openTree} disabled={busy}>Otevřít rodokmen…</button>
    <button onclick={saveAs} disabled={busy || !tree}>Uložit jako…</button>
    {#if tree}
      <button onclick={back} disabled={historyPos <= 0} title="Zpět (Alt+←)">←</button>
      <button onclick={forward} disabled={historyPos >= history.length - 1} title="Vpřed (Alt+→)">→</button>
      <span class="title">
        {tree.name}
        {#if tree.unsaved_import}<span class="badge">převedeno, neuloženo</span>{/if}
      </span>
    {/if}
    <span class="spacer"></span>
    {#if tree}
      <button onclick={() => (showInfo = !showInfo)} class:on={showInfo}>
        O rodokmenu{#if tree.report?.warnings.length}<span class="count-badge" title="Upozornění při převodu">{tree.report.warnings.length}</span>{/if}
      </button>
    {/if}
    {#if info}<span class="muted small">verze {info.app_version}</span>{/if}
  </header>

  {#if error}
    <div class="error">{error}</div>
  {/if}

  {#if passwordFor}
    <form
      class="password"
      onsubmit={(e) => {
        e.preventDefault();
        load(passwordFor!, password);
      }}
    >
      <span>Rodokmen je chráněný heslem.</span>
      <!-- svelte-ignore a11y_autofocus -->
      <input type="password" bind:value={password} placeholder="Heslo" autofocus />
      <button type="submit" disabled={busy}>Otevřít</button>
      <button type="button" onclick={() => (passwordFor = null)}>Zrušit</button>
      {#if passwordError}<span class="error-text">{passwordError}</span>{/if}
    </form>
  {/if}

  {#if tree}
    <div class="main">
      <aside>
        <input class="search" type="search" bind:value={query} placeholder="Hledat osobu…" />
        <div class="count muted small">{filtered.length} z {tree.people.length} osob</div>
        <ul>
          {#each filtered as p (p.id)}
            <li>
              <button class:active={p.id === selected} onclick={() => go(p.id)}>
                <span class="sex {p.sex}"></span>
                <span class="name">{fullName(p)}</span>
                <span class="dates muted small">{lifespan(p)}</span>
              </button>
            </li>
          {/each}
        </ul>
      </aside>

      <section class="detail">
        {#if showInfo}
          <div class="info">
        <h2>Rodokmen</h2>
        <table>
          <tbody>
            <tr><td>Osoby</td><td>{tree.stats.people}</td></tr>
            <tr><td>Rodiny</td><td>{tree.stats.families}</td></tr>
            <tr><td>Události</td><td>{tree.stats.events}</td></tr>
            <tr><td>Fotky, dokumenty a portréty</td><td>{tree.stats.media}</td></tr>
            <tr><td>Skupiny</td><td>{tree.stats.groups}</td></tr>
            {#if tree.path}<tr><td>Soubor</td><td class="small">{tree.path}</td></tr>{/if}
          </tbody>
        </table>

        {#if tree.report}
          <h2>Převod ze staré verze</h2>
          <p class="small">
            Formát {tree.report.format}{tree.report.saved_by ? `, uloženo verzí ${tree.report.saved_by}` : ""}.
            {#if tree.unsaved_import}Rodokmen uložte v novém formátu přes „Uložit jako…“. Původní soubor zůstane beze změny.{/if}
          </p>
          {#if tree.report.warnings.length}
            <details>
              <summary>Upozornění ({tree.report.warnings.length})</summary>
              <ul class="warnings small">
                {#each tree.report.warnings as w}<li>{w}</li>{/each}
              </ul>
            </details>
          {:else}
            <p class="small">Vše proběhlo bez upozornění.</p>
          {/if}
        {/if}
          </div>
        {/if}
        {#if card}
          <PersonCardView {card} onselect={go} />
        {:else if tree.people.length === 0}
          <p class="muted">Rodokmen neobsahuje žádné osoby.</p>
        {/if}
      </section>
    </div>
  {:else}
    <div class="empty">
      <h1>Ancestry 2</h1>
      <p>Otevřete rodokmen. Program umí i soubory ze staré verze Ancestry (.rodz, .rodx, .rod).</p>
      <button class="primary" onclick={openTree} disabled={busy}>Otevřít rodokmen…</button>
    </div>
  {/if}
</div>

<style>
  :global(body) {
    margin: 0;
    font-family: system-ui, -apple-system, "Segoe UI", sans-serif;
    font-size: 14px;
    color: #1f2328;
    background: #f6f7f9;
    --border: #d8dce2;
    --panel: #ffffff;
    --accent: #2f6fde;
    --muted: #6b7280;
  }
  @media (prefers-color-scheme: dark) {
    :global(body) {
      color: #e6e6e6;
      background: #1b1d21;
      --border: #3a3e45;
      --panel: #24272c;
      --accent: #6ea1ff;
      --muted: #9aa1ab;
    }
  }
  .app { display: flex; flex-direction: column; height: 100vh; }
  header {
    display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 0.75rem;
    border-bottom: 1px solid var(--border); background: var(--panel);
  }
  .brand { margin-right: 0.5rem; }
  .title { margin-left: 0.75rem; font-weight: 600; }
  .badge {
    margin-left: 0.5rem; font-size: 0.75rem; font-weight: 500; padding: 0.1rem 0.4rem;
    border-radius: 0.3rem; background: #fff3cd; color: #7a5a00;
  }
  .spacer { flex: 1; }
  button {
    font: inherit; padding: 0.3rem 0.7rem; border: 1px solid var(--border); border-radius: 0.35rem;
    background: var(--panel); color: inherit; cursor: pointer;
  }
  button:disabled { opacity: 0.5; cursor: default; }
  button.primary { background: var(--accent); color: white; border-color: var(--accent); padding: 0.5rem 1rem; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .error { padding: 0.5rem 0.75rem; background: #fde8e8; color: #8a1c1c; }
  .error-text { color: #c0392b; }
  .password { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 0.75rem; background: var(--panel); border-bottom: 1px solid var(--border); }
  input { font: inherit; padding: 0.3rem 0.5rem; border: 1px solid var(--border); border-radius: 0.35rem; background: var(--panel); color: inherit; }
  .main { flex: 1; display: flex; min-height: 0; }
  aside { width: 22rem; display: flex; flex-direction: column; border-right: 1px solid var(--border); background: var(--panel); }
  .search { margin: 0.5rem; }
  .count { padding: 0 0.75rem 0.25rem; }
  aside ul { list-style: none; margin: 0; padding: 0; overflow-y: auto; flex: 1; }
  aside li button {
    width: 100%; text-align: left; border: none; border-radius: 0; padding: 0.35rem 0.75rem;
    display: grid; grid-template-columns: 0.6rem 1fr; column-gap: 0.5rem; background: transparent;
  }
  aside li button:hover { background: color-mix(in srgb, var(--accent) 8%, transparent); }
  aside li button.active { background: color-mix(in srgb, var(--accent) 18%, transparent); }
  .sex { width: 0.5rem; height: 0.5rem; border-radius: 50%; margin-top: 0.35rem; grid-row: span 2; background: #9aa1ab; }
  .sex.Male { background: #4a86e8; }
  .sex.Female { background: #e06c9f; }
  .dates { grid-column: 2; }
  .detail { flex: 1; padding: 1.5rem 2rem; overflow-y: auto; }
  .info {
    max-width: 52rem; margin-bottom: 1.5rem; padding: 0.25rem 1rem 1rem; border: 1px solid var(--border);
    border-radius: 0.6rem; background: var(--panel);
  }
  .info h2 { margin-top: 1rem; font-size: 1rem; }
  .count-badge {
    margin-left: 0.4rem; padding: 0 0.35rem; border-radius: 1rem; font-size: 0.75rem;
    background: #fff3cd; color: #7a5a00;
  }
  header button.on { background: color-mix(in srgb, var(--accent) 18%, var(--panel)); }
  table { border-collapse: collapse; }
  td { padding: 0.2rem 1.5rem 0.2rem 0; }
  td:last-child { font-variant-numeric: tabular-nums; }
  .warnings { max-height: 16rem; overflow-y: auto; }
  .empty { margin: auto; text-align: center; max-width: 30rem; }
</style>
