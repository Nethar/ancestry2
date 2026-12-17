<script lang="ts">
  // Průvodce spojením s jiným rodokmenem: výběr souboru, shodné osoby (automaticky
  // rozpoznané i ručně označené), volba správných údajů tam, kde se liší, a spojení
  // jako jeden krok, který jde vrátit tlačítkem Zpět.
  import { invoke } from "@tauri-apps/api/core";
  import { open } from "@tauri-apps/plugin-dialog";
  import Modal from "$lib/Modal.svelte";
  import PersonPicker from "$lib/PersonPicker.svelte";
  import { lifespan } from "$lib/labels";
  import type { Edited } from "$lib/types";
  import type { FeatureProps } from "../types";
  import { imageUrl } from "../media/api";

  let { app, onclose }: FeatureProps = $props();

  interface MergePerson {
    id: number;
    name: string;
    sex: string;
    lifespan: string;
    ident: string;
    parents: string;
    matched: number | null;
    reason: string;
  }
  interface Proposal {
    persons: MergePerson[];
    families: number;
    media: number;
  }
  interface Conflict {
    key: string;
    subject: string;
    person: number | null;
    label: string;
    this_value: string;
    other_value: string;
    this_media: number | null;
    other_media: number | null;
  }
  interface Report {
    added_persons: number;
    merged_persons: number;
    added_families: number;
    merged_families: number;
    added_media: number;
    same_media: number;
  }

  let step = $state<"file" | "persons" | "conflicts">("file");
  let path = $state("");
  let password = $state("");
  let needsPassword = $state(false);
  let sameIdent = $state(false);
  let busy = $state(false);
  let error = $state("");
  let name = $state("");
  let proposal = $state<Proposal | null>(null);
  /** osoba druhého rodokmenu → osoba tohoto (null = samostatná) */
  let pairs = $state<Record<number, number | null>>({});
  let reasons = $state<Record<number, string>>({});
  let filter = $state<"all" | "matched" | "single">("all");
  let query = $state("");
  let choosing = $state<MergePerson | null>(null);
  let chosen = $state<number | null>(null);
  let conflicts = $state<Conflict[]>([]);
  let choices = $state<Record<string, boolean>>({});
  let previews = $state<Record<number, string>>({});

  const msg = (e: unknown) => (e as { message?: string })?.message ?? String(e);
  const thisPerson = (id: number | null) => (id === null ? undefined : app.people.find((p) => p.id === id));
  const thisName = (id: number | null) => {
    const p = thisPerson(id);
    return p ? [p.given, p.surname || p.birth_surname].filter(Boolean).join(" ") || "(bez jména)" : "";
  };

  async function pickFile() {
    const preset = (globalThis as { __mergePick?: string }).__mergePick;
    const result =
      preset ??
      (await open({
        multiple: false,
        filters: [{ name: "Rodokmeny Ancestry", extensions: ["ancestry", "rodz", "rodx", "rod"] }],
      }));
    if (typeof result === "string") {
      path = result;
      needsPassword = false;
      password = "";
      await start();
    }
  }

  async function start() {
    busy = true;
    error = "";
    try {
      const r = await invoke<{ name: string; proposal: Proposal }>("merge_open", {
        path,
        password: password || null,
        options: { same_ident: sameIdent },
      });
      name = r.name;
      setProposal(r.proposal);
      step = "persons";
    } catch (e) {
      const code = (e as { code?: string })?.code;
      if (code === "password_required" || code === "wrong_password") {
        needsPassword = true;
        if (code === "wrong_password") error = "Heslo nesouhlasí.";
      } else error = msg(e);
    } finally {
      busy = false;
    }
  }

  function setProposal(p: Proposal) {
    proposal = p;
    pairs = Object.fromEntries(p.persons.map((x) => [x.id, x.matched]));
    reasons = Object.fromEntries(p.persons.map((x) => [x.id, x.reason]));
  }

  async function rematch() {
    busy = true;
    try {
      setProposal(await invoke<Proposal>("merge_proposal", { options: { same_ident: sameIdent } }));
    } catch (e) {
      error = msg(e);
    } finally {
      busy = false;
    }
  }

  function fold(s: string): string {
    return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  }

  const persons = $derived(proposal?.persons ?? []);
  const matchedCount = $derived(persons.filter((p) => pairs[p.id] != null).length);
  const visible = $derived(
    persons.filter(
      (p) =>
        (filter === "all" || (filter === "matched") === (pairs[p.id] != null)) &&
        (!query.trim() || fold(`${p.name} ${p.lifespan} ${p.ident}`).includes(fold(query.trim()))),
    ),
  );
  const pairList = $derived(
    Object.entries(pairs)
      .filter(([, t]) => t != null)
      .map(([o, t]) => [Number(o), t as number] as [number, number]),
  );

  function setPair(other: number, target: number | null) {
    const next = { ...pairs };
    if (target !== null) {
      // jedna osoba tohoto rodokmenu může být spojená jen s jednou osobou druhého
      for (const [o, t] of Object.entries(next)) if (t === target) next[Number(o)] = null;
    }
    next[other] = target;
    pairs = next;
    reasons = { ...reasons, [other]: target === null ? "" : "označeno ručně" };
  }

  async function toConflicts() {
    busy = true;
    error = "";
    try {
      conflicts = await invoke<Conflict[]>("merge_conflicts", { pairs: pairList });
      choices = Object.fromEntries(conflicts.map((c) => [c.key, choices[c.key] ?? false]));
      for (const c of conflicts) if (c.other_media !== null) loadPreview(c.other_media);
      step = "conflicts";
    } catch (e) {
      error = msg(e);
    } finally {
      busy = false;
    }
  }

  async function loadPreview(id: number) {
    if (previews[id]) return;
    try {
      const bytes = await invoke<ArrayBuffer>("merge_media", { id });
      previews = { ...previews, [id]: URL.createObjectURL(new Blob([bytes])) };
    } catch {
      // náhled chybí, volba jde udělat i bez něj
    }
  }

  const groups = $derived(
    conflicts.reduce<{ subject: string; items: Conflict[] }[]>((acc, c) => {
      const last = acc[acc.length - 1];
      if (last && last.subject === c.subject) last.items.push(c);
      else acc.push({ subject: c.subject, items: [c] });
      return acc;
    }, []),
  );

  function all(other: boolean) {
    choices = Object.fromEntries(conflicts.map((c) => [c.key, other]));
  }

  async function merge() {
    busy = true;
    error = "";
    try {
      const edited = await invoke<Edited<Report>>("merge_apply", { pairs: pairList, choices });
      app.applyEdited(edited as Edited<unknown>);
      const r = edited.value;
      app.notify(
        `Spojeno: ${r.merged_persons} shodných osob, ${r.added_persons} nových, ` +
          `${r.added_families + r.merged_families} svazků, ${r.added_media} nových souborů` +
          (r.same_media ? ` (${r.same_media} stejných se nezdvojilo)` : "") +
          ". Celé spojení jde vrátit tlačítkem Zpět.",
      );
      finish();
    } catch (e) {
      error = msg(e);
    } finally {
      busy = false;
    }
  }

  function finish() {
    invoke("merge_close").catch(() => {});
    for (const url of Object.values(previews)) URL.revokeObjectURL(url);
    onclose();
  }
</script>

{#if !choosing}
<Modal title={name ? `Spojit s rodokmenem ${name}` : "Spojit s jiným rodokmenem"} onclose={finish} wide>
  {#if step === "file"}
    <p>
      Osoby, svazky, fotky a soubory z jiného rodokmenu se připojí k tomuto. Shodné osoby program
      rozpozná sám, můžete je ale opravit. Kde se údaje liší, vyberete správný. Druhý rodokmen se nezmění
      a celé spojení jde vrátit tlačítkem Zpět.
    </p>
    <label class="check">
      <input type="checkbox" bind:checked={sameIdent} />
      Osoby se stejným ID považovat za shodné, když souhlasí aspoň jméno nebo příjmení
    </label>
    {#if needsPassword}
      <form class="password" onsubmit={(e) => { e.preventDefault(); start(); }}>
        <!-- svelte-ignore a11y_autofocus -->
        <label>Rodokmen je chráněný heslem: <input type="password" bind:value={password} autofocus /></label>
        <button type="submit" disabled={busy}>Otevřít</button>
      </form>
    {/if}
  {:else if step === "persons"}
    <p class="muted small">
      V rodokmenu {name} je {persons.length} osob, {proposal?.families} svazků a {proposal?.media} fotek a souborů.
      <b>{matchedCount}</b> osob se spojí se shodnými, <b>{persons.length - matchedCount}</b> přibude.
    </p>
    <div class="bar">
      <div class="tabs" role="tablist">
        {#each [["all", `Všechny (${persons.length})`], ["matched", `Spojované (${matchedCount})`], ["single", `Samostatné (${persons.length - matchedCount})`]] as [key, label]}
          <button role="tab" class:on={filter === key} aria-selected={filter === key} onclick={() => (filter = key as typeof filter)}>{label}</button>
        {/each}
      </div>
      <input type="search" bind:value={query} placeholder="Hledat…" />
      <label class="check small" title="Znovu rozpoznat shodné osoby">
        <input type="checkbox" bind:checked={sameIdent} onchange={rematch} /> shoda podle ID
      </label>
    </div>
    <table>
      <thead><tr><th>Osoba v rodokmenu {name}</th><th>Shodná osoba v tomto rodokmenu</th><th></th></tr></thead>
      <tbody>
        {#each visible as p (p.id)}
          {@const t = pairs[p.id] ?? null}
          <tr class:matched={t !== null}>
            <td>
              <div><span class="sex {p.sex}"></span>{p.name || "(bez jména)"}</div>
              <div class="muted small">{[p.lifespan, p.parents && `rodiče ${p.parents}`, `ID ${p.ident}`].filter(Boolean).join(" · ")}</div>
            </td>
            <td>
              {#if t !== null}
                <div>{thisName(t)} <span class="muted small">{thisPerson(t) ? lifespan(thisPerson(t)!) : ""}</span></div>
                <div class="muted small">{reasons[p.id]}</div>
              {:else}
                <span class="muted">přibude jako nová osoba</span>
              {/if}
            </td>
            <td class="actions">
              {#if t !== null}
                <button onclick={() => setPair(p.id, null)} title="Nejde o stejnou osobu">Jiná osoba</button>
              {/if}
              <button onclick={() => { choosing = p; chosen = t; }}>{t !== null ? "Změnit…" : "Shodná s…"}</button>
            </td>
          </tr>
        {:else}
          <tr><td colspan="3" class="muted">Nikdo nevyhovuje.</td></tr>
        {/each}
      </tbody>
    </table>
  {:else}
    {#if !conflicts.length}
      <p>U shodných osob se žádné údaje neliší. Chybějící údaje se doplní z druhého rodokmenu.</p>
    {:else}
      <p class="muted small">
        Tyto údaje se u shodných osob liší. Vyberte správné; chybějící údaje se doplní samy.
        <button class="link" onclick={() => all(false)}>vše z tohoto</button>
        <button class="link" onclick={() => all(true)}>vše z rodokmenu {name}</button>
      </p>
      <div class="conflicts">
        {#each groups as g}
          <h3>{g.subject || "(bez jména)"}</h3>
          {#each g.items as c (c.key)}
            <div class="conflict">
              <span class="label">{c.label}</span>
              <label class="option" class:on={!choices[c.key]}>
                <input type="radio" name={c.key} checked={!choices[c.key]} onchange={() => (choices[c.key] = false)} />
                {#if c.this_media !== null}
                  <img src={imageUrl(c.this_media)} alt="Portrét v tomto rodokmenu" />
                {:else}{c.this_value}{/if}
                <span class="muted small">tento</span>
              </label>
              <label class="option" class:on={choices[c.key]}>
                <input type="radio" name={c.key} checked={choices[c.key]} onchange={() => (choices[c.key] = true)} />
                {#if c.other_media !== null}
                  {#if previews[c.other_media]}<img src={previews[c.other_media]} alt="Portrét v druhém rodokmenu" />{:else}<span class="muted">(obrázek)</span>{/if}
                {:else}{c.other_value}{/if}
                <span class="muted small">{name}</span>
              </label>
            </div>
          {/each}
        {/each}
      </div>
    {/if}
  {/if}

  {#if error}<p class="error">{error}</p>{/if}

  {#snippet footer()}
    {#if step === "persons"}
      <button onclick={() => { step = "file"; invoke("merge_close"); }}>Jiný rodokmen</button>
    {:else if step === "conflicts"}
      <button onclick={() => (step = "persons")}>← Shodné osoby</button>
    {/if}
    <span style="flex: 1"></span>
    <button onclick={finish}>Zrušit</button>
    {#if step === "file"}
      <button class="primary" onclick={pickFile} disabled={busy}>{busy ? "Načítám…" : "Vybrat rodokmen…"}</button>
    {:else if step === "persons"}
      <button class="primary" onclick={toConflicts} disabled={busy}>Pokračovat</button>
    {:else}
      <button class="primary" onclick={merge} disabled={busy}>{busy ? "Spojuji…" : "Spojit rodokmeny"}</button>
    {/if}
  {/snippet}
</Modal>
{/if}

{#if choosing}
  {@const other = choosing}
  <Modal title={`Shodná osoba pro ${other.name || "(bez jména)"}`} onclose={() => (choosing = null)}>
    <p class="muted small">{[other.lifespan, other.parents && `rodiče ${other.parents}`].filter(Boolean).join(" · ")}</p>
    <PersonPicker people={app.people} bind:selected={chosen} />
    {#snippet footer()}
      <button onclick={() => (choosing = null)}>Zrušit</button>
      <button
        class="primary"
        disabled={chosen === null}
        onclick={() => {
          setPair(other.id, chosen);
          choosing = null;
        }}>Označit jako shodnou</button
      >
    {/snippet}
  </Modal>
{/if}

<style>
  p { margin: 0 0 0.75rem; }
  .check { display: flex; gap: 0.4rem; align-items: center; }
  .password { display: flex; gap: 0.5rem; align-items: center; margin-top: 0.75rem; }
  .bar { display: flex; gap: 0.6rem; align-items: center; margin-bottom: 0.5rem; flex-wrap: wrap; }
  .bar input[type="search"] { flex: 1; min-width: 8rem; }
  .tabs { display: flex; gap: 0.3rem; }
  .tabs button { font-size: 0.8rem; padding: 0.2rem 0.55rem; border-radius: 1rem; }
  .tabs button.on { border-color: var(--accent); color: var(--accent); }
  table { width: 100%; border-collapse: collapse; }
  th { text-align: left; font-weight: 500; font-size: 0.8rem; color: var(--muted); padding: 0.2rem 0.4rem; }
  td { padding: 0.35rem 0.4rem; border-top: 1px solid var(--border); vertical-align: top; }
  tr.matched td:nth-child(2) { color: var(--accent); }
  .actions { white-space: nowrap; text-align: right; }
  .actions button { font-size: 0.8rem; padding: 0.15rem 0.5rem; }
  .sex { display: inline-block; width: 0.5rem; height: 0.5rem; border-radius: 50%; background: #9aa1ab; margin-right: 0.4rem; }
  .sex.M { background: #4a86e8; }
  .sex.F { background: #e06c9f; }
  .conflicts h3 { font-size: 0.9rem; margin: 0.9rem 0 0.3rem; }
  .conflict { display: grid; grid-template-columns: 10rem 1fr 1fr; gap: 0.5rem; align-items: stretch; margin-bottom: 0.35rem; }
  .conflict .label { color: var(--muted); font-size: 0.85rem; padding-top: 0.35rem; }
  .option {
    display: flex; gap: 0.4rem; align-items: center; padding: 0.3rem 0.5rem; border: 1px solid var(--border);
    border-radius: 0.35rem; cursor: pointer;
  }
  .option.on { border-color: var(--accent); background: color-mix(in srgb, var(--accent) 8%, transparent); }
  .option img { width: 4.5rem; height: 5.5rem; object-fit: cover; border-radius: 0.25rem; }
  .option .small { margin-left: auto; }
  .link { border: none; background: transparent; color: var(--accent); padding: 0 0.3rem; font-size: 0.85rem; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .error { color: #c0392b; margin-top: 0.75rem; }
</style>
