<script lang="ts">
  // Detail fotky, dokumentu nebo souboru: náhled, název, rok, komentář, osoby,
  // uložení na disk, otevření, přepojení chybějícího souboru a smazání.
  import { ask } from "@tauri-apps/plugin-dialog";
  import { untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import PersonChip from "$lib/PersonChip.svelte";
  import PersonPicker from "$lib/PersonPicker.svelte";
  import type { Edited, PersonSummary } from "$lib/types";
  import MediaThumb from "./MediaThumb.svelte";
  import {
    api,
    caption,
    errorText,
    fileName,
    KIND_LABELS,
    pickFiles,
    pickSavePath,
    personsLabel,
    sizeLabel,
    type MediaDetail,
  } from "./api";

  let {
    id,
    ids = [],
    person = null,
    people,
    onchanged,
    onerror,
    onselect,
    onclose,
  }: {
    id: number;
    /** Sousední média pro listování šipkami. */
    ids?: number[];
    /** Osoba, u které se detail otevřel (nabídne „Odebrat od osoby“). */
    person?: { id: number; name: string } | null;
    people: PersonSummary[];
    onchanged: (edited: Edited<unknown>) => void;
    onerror: (message: string) => void;
    onselect?: (person: number) => void;
    onclose: () => void;
  } = $props();

  let current = $state(untrack(() => id));
  let detail = $state<MediaDetail | null>(null);
  let form = $state({ kind: "photo", title: "", year: "", comment: "" });
  let version = $state(0);
  let assigning = $state(false);
  let assignTo = $state<number | null>(null);

  /** Načte detail; rozepsané změny ve formuláři ponechá, pokud `reset` není true. */
  async function load(reset = false) {
    try {
      const keep = !reset && dirty;
      detail = await api.detail(current);
      const m = detail.item;
      if (!keep) form = { kind: m.kind, title: m.title, year: m.year, comment: m.comment };
    } catch (e) {
      onerror(errorText(e));
      onclose();
    }
  }
  $effect(() => {
    void current;
    load(true);
  });

  const dirty = $derived(
    !!detail &&
      (form.kind !== detail.item.kind ||
        form.title !== detail.item.title ||
        form.year !== detail.item.year ||
        form.comment !== detail.item.comment),
  );
  const index = $derived(ids.indexOf(current));

  /** Provede úpravu a načte detail znovu. */
  async function run<T>(action: () => Promise<Edited<T>>): Promise<T | undefined> {
    try {
      const edited = await action();
      onchanged(edited as Edited<unknown>);
      version++;
      return edited.value;
    } catch (e) {
      onerror(errorText(e));
      return undefined;
    }
  }

  async function saveForm(): Promise<boolean> {
    if (!dirty) return true;
    const ok = (await run(() => api.update(current, $state.snapshot(form)))) !== undefined;
    if (ok) await load(true);
    return ok;
  }

  async function go(delta: number) {
    const next = ids[index + delta];
    if (next === undefined) return;
    if (await saveForm()) current = next;
  }

  async function close() {
    if (await saveForm()) onclose();
  }

  async function saveToDisk() {
    if (!detail) return;
    const m = detail.item;
    const path = await pickSavePath(m.title || fileName(m.linked_path ?? "soubor"), m.file_type);
    if (!path) return;
    try {
      await api.save(current, path);
    } catch (e) {
      onerror(errorText(e));
    }
  }

  async function openExternally() {
    try {
      await api.open(current);
    } catch (e) {
      onerror(errorText(e));
    }
  }

  async function relink() {
    const [path] = await pickFiles(false, false);
    if (!path) return;
    const fix = await run(() => api.relink(current, path));
    await load();
    if (fix) {
      const yes = await ask(
        `Ve stejném umístění se našlo dalších ${fix.found} chybějících souborů.\n\nNahradit ve všech cestách k souborům\n${fix.from}\nza\n${fix.to}?`,
        { title: "Přepojit další soubory", okLabel: "Nahradit", cancelLabel: "Ne" },
      );
      if (yes) await run(() => api.replacePaths(fix.from, fix.to));
    }
  }

  async function embed() {
    await run(() => api.embed([current]));
    await load();
  }

  async function assign() {
    if (assignTo === null) return;
    const to = assignTo;
    await run(() => api.assign([current], [to]));
    assigning = false;
    assignTo = null;
    await load();
  }

  async function unassign(personId: number) {
    await run(() => api.unassign(current, personId));
    if (person && personId === person.id) onclose();
    else await load();
  }

  async function remove() {
    if (!detail) return;
    const n = detail.item.persons + detail.item.portraits;
    const who = n > 1 ? ` Má ji ${personsLabel(n)}.` : "";
    const yes = await ask(
      `Smazat „${caption(detail.item)}“ z celého rodokmenu?${who} Krok jde vrátit tlačítkem Zpět.`,
      { title: "Smazat úplně", kind: "warning", okLabel: "Smazat", cancelLabel: "Ponechat" },
    );
    if (!yes) return;
    if ((await run(() => api.remove([current]))) !== undefined) onclose();
  }
</script>

<svelte:window
  onkeydown={(e) => {
    const target = e.target as HTMLElement;
    if (["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)) return;
    if (e.key === "ArrowLeft") go(-1);
    if (e.key === "ArrowRight") go(1);
  }}
/>

<Modal title={detail ? caption(detail.item) : "Soubor"} onclose={close} wide>
  {#if detail}
    {@const m = detail.item}
    <div class="layout">
      <div class="preview">
        <button class="image" onclick={openExternally} title="Otevřít v programu pro prohlížení">
          <MediaThumb item={m} {version} fit="contain" />
        </button>
        {#if ids.length > 1}
          <div class="nav">
            <button onclick={() => go(-1)} disabled={index <= 0} title="Předchozí (←)">‹</button>
            <span class="muted small">{index + 1} / {ids.length}</span>
            <button onclick={() => go(1)} disabled={index >= ids.length - 1} title="Další (→)">›</button>
          </div>
        {/if}
        <div class="buttons">
          <button onclick={openExternally} disabled={m.missing}>Otevřít</button>
          <button onclick={saveToDisk} disabled={m.missing}>Uložit na disk…</button>
        </div>
      </div>
      <div class="fields">
        <label>Druh
          <select bind:value={form.kind}>
            {#each ["photo", "document", "file", ...(m.kind === "portrait" ? ["portrait"] : [])] as k}
              <option value={k}>{KIND_LABELS[k]}</option>
            {/each}
          </select>
        </label>
        <label>Název <input bind:value={form.title} /></label>
        <label>Rok <input bind:value={form.year} class="year" /></label>
        <label>Komentář <textarea rows="4" bind:value={form.comment}></textarea></label>

        <div class="info small">
          <span>{m.file_type.toUpperCase() || "Soubor"}{m.size !== null ? `, ${sizeLabel(m.size)}` : ""}</span>
          {#if m.embedded}
            <span class="muted">uloženo v rodokmenu</span>
          {:else}
            <span class="path" class:missing={m.missing} title={m.linked_path ?? ""}>
              {m.missing ? "Soubor chybí: " : "Odkaz: "}{m.linked_path}
            </span>
            <span class="row">
              <button onclick={relink}>{m.missing ? "Najít soubor…" : "Změnit cestu…"}</button>
              {#if !m.missing}
                <button onclick={embed} title="Zkopíruje soubor do rodokmenu, pak už na disku nemusí být">Uložit do rodokmenu</button>
              {/if}
            </span>
          {/if}
        </div>

        <div class="persons">
          <div class="label">Osoby ({detail.persons.length})</div>
          <div class="chips">
            {#each detail.persons as p (p.id)}
              <PersonChip
                person={p}
                onselect={(pid) => {
                  onselect?.(pid);
                  close();
                }}
                onremove={() => unassign(p.id)}
                removeTitle="Odebrat od této osoby"
              />
            {/each}
          </div>
          {#if detail.portraits.length}
            <div class="label">Portrét u: {detail.portraits.map((p) => p.name).join(", ")}</div>
          {/if}
          {#if assigning}
            <div class="assign">
              <PersonPicker {people} exclude={detail.persons.map((p) => p.id)} bind:selected={assignTo} />
              <div class="row">
                <button onclick={() => (assigning = false)}>Zrušit</button>
                <button class="primary" onclick={assign} disabled={assignTo === null}>Přiřadit</button>
              </div>
            </div>
          {:else}
            <button class="link" onclick={() => (assigning = true)}>+ Přiřadit další osobě</button>
          {/if}
        </div>
      </div>
    </div>
  {/if}
  {#snippet footer()}
    <button class="danger" onclick={remove}>Smazat úplně</button>
    {#if person && detail?.persons.some((p) => p.id === person.id)}
      <button onclick={() => unassign(person.id)}>Odebrat od osoby {person.name}</button>
    {/if}
    <span style="flex: 1"></span>
    {#if dirty}<button onclick={() => load(true)}>Vrátit změny</button>{/if}
    <button class={dirty ? "primary" : ""} onclick={close}>{dirty ? "Uložit" : "Zavřít"}</button>
  {/snippet}
</Modal>

<style>
  .layout { display: grid; grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr); gap: 1.25rem; }
  .preview { display: flex; flex-direction: column; gap: 0.5rem; }
  .image {
    padding: 0; height: 22rem; overflow: hidden; border-radius: 0.4rem; background: #0001; cursor: zoom-in;
  }
  .nav { display: flex; justify-content: center; align-items: center; gap: 0.75rem; }
  .buttons, .row { display: flex; gap: 0.4rem; flex-wrap: wrap; }
  .fields { display: flex; flex-direction: column; gap: 0.6rem; }
  label { display: flex; flex-direction: column; gap: 0.2rem; font-size: 0.85rem; color: var(--muted); }
  label :global(input), label select, label textarea { color: var(--fg, inherit); }
  .year { width: 6rem; }
  textarea { resize: vertical; }
  .info { display: flex; flex-direction: column; gap: 0.3rem; }
  .path { word-break: break-all; color: var(--muted); }
  .path.missing { color: #c0392b; }
  .label { font-size: 0.85rem; color: var(--muted); margin: 0.3rem 0; }
  .chips { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .assign { display: flex; flex-direction: column; gap: 0.4rem; margin-top: 0.4rem; }
  .assign .row { justify-content: flex-end; }
  .link { border: none; background: transparent; color: var(--accent); padding: 0.3rem 0; text-align: left; }
  .danger { color: #c0392b; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  @media (max-width: 40rem) { .layout { grid-template-columns: 1fr; } }
</style>
