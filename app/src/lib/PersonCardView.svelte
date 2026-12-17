<script lang="ts">
  // Karta osoby: nahoře rodiče a sourozenci, uprostřed osoba a její údaje,
  // dole partneři a děti. Každý příbuzný je odkaz na svou kartu.
  import { invoke } from "@tauri-apps/api/core";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import SummaryDialog from "./SummaryDialog.svelte";
  import KinDialog from "./KinDialog.svelte";
  import type { ViewData } from "./viewLayout";
  import { ask } from "@tauri-apps/plugin-dialog";
  import FamilyEditor from "./FamilyEditor.svelte";
  import Modal from "./Modal.svelte";
  import PersonChip from "./PersonChip.svelte";
  import PersonEditor from "./PersonEditor.svelte";
  import RelativeDialog from "./RelativeDialog.svelte";
  import { cardToData, newPersonData } from "./edit";
  import {
    attributeLabel,
    bySex,
    detailLabel,
    eventLabel,
    femaleSurname,
    maleSurname,
    mediaUrl,
    relationLabel,
    unionLabel,
  } from "./labels";
  import type {
    CardEvent,
    Edited,
    EventData,
    MediaInfo,
    PersonCard,
    PersonData,
    PersonSummary,
    Relative,
    RelativeSource,
    Sex,
    UiError,
    Union,
    Warning,
  } from "./types";
  import { featuresIn } from "./features/registry";
  import type { Feature } from "./features/types";

  let {
    card,
    people,
    customLabels,
    onselect,
    onchanged,
    onerror,
    onsaveview,
    onfeature,
  }: {
    card: PersonCard;
    people: PersonSummary[];
    customLabels: string[];
    onselect: (id: number) => void;
    /** Po úpravě: nové údaje rodokmenu a případně osoba, na kterou přejít. */
    onchanged: (edited: Edited<unknown>, goTo?: number) => void;
    onerror: (message: string) => void;
    onsaveview?: (data: ViewData, name: string) => void;
    /** Otevře samostatnou funkci z nabídky „person“ (viz $lib/features). */
    onfeature?: (f: Feature) => void;
  } = $props();

  let kinTab = $state<"kin" | "relation" | null>(null);

  // Otevřené dialogy
  let editing = $state<PersonData | null>(null);
  let adding = $state<{ relative: Relative; title: string; initial: PersonData } | null>(null);
  let editingUnion = $state<Union | null>(null);
  let summary = $state<{ title: string; family: number | null; file: string } | null>(null);

  /** Odkaz pro e-mail, web a telefon (v Ancestry 1 tlačítka Napiš a Otevři). */
  function contactUrl(kind: string, value: string): string | null {
    const v = value.trim();
    if (!v) return null;
    if (kind === "email" && /^[^\s@]+@[^\s@]+$/.test(v)) return `mailto:${v}`;
    if (kind === "web") return /^https?:\/\//i.test(v) ? v : `https://${v}`;
    if (kind === "phone") return `tel:${v.replace(/[^\d+]/g, "")}`;
    return null;
  }
  const mine = $derived(people.find((x) => x.id === card.person.id));
  const filledPct = $derived(mine?.filled ?? null);
  let identEdit = $state<string | null>(null);
  async function saveIdent() {
    if (identEdit === null) return;
    if (await run("set_identifier", { person: p.id, ident: identEdit })) identEdit = null;
  }

  async function run<T>(cmd: string, args: Record<string, unknown>, goTo?: (v: T) => number | undefined) {
    try {
      const edited = await invoke<Edited<T>>(cmd, args);
      onchanged(edited as Edited<unknown>, goTo?.(edited.value));
      return true;
    } catch (e) {
      onerror((e as UiError).message ?? String(e));
      return false;
    }
  }

  function checkFor(id: number | null, relative: Relative | null) {
    return (data: PersonData) =>
      invoke<Warning[]>("check_person", {
        id,
        data,
        anchor: relative ? p.id : null,
        relative,
      });
  }

  async function saveEdit() {
    if (!editing) return;
    if (await run("update_person", { id: p.id, data: $state.snapshot(editing) })) editing = null;
  }

  async function deletePerson() {
    const ok = await ask(`Opravdu smazat osobu ${p.name || "(bez jména)"}? Krok jde vrátit tlačítkem Zpět.`, {
      title: "Smazat osobu",
      kind: "warning",
      okLabel: "Smazat",
      cancelLabel: "Ponechat",
    });
    if (!ok) return;
    const next = card.parents[0]?.father?.id ?? card.parents[0]?.mother?.id ?? card.unions[0]?.partner?.id;
    if (await run("delete_person", { id: p.id }, () => next)) editing = null;
  }

  function startAdd(relative: Relative, title: string, sex: Sex | null, surname = "") {
    adding = { relative, title, initial: newPersonData(sex, surname) };
  }

  /** Příjmení po otci pro děti a sourozence. */
  function familySurname(): string {
    const father = card.parents[0]?.father;
    const own = primary?.surname ?? "";
    if (p.sex === "Male") return own;
    return father?.name.split(" ").slice(1).join(" ") || maleSurname(own);
  }

  function childSurname(u: Union | null): string {
    if (p.sex === "Male") return primary?.surname ?? "";
    const partnerName = u?.partner?.sex === "Male" ? u.partner.name.split(" ").slice(1).join(" ") : "";
    return partnerName || maleSurname(primary?.surname ?? "");
  }

  async function saveRelative(source: RelativeSource) {
    if (!adding) return;
    const ok = await run<number>(
      "add_relative",
      { anchor: p.id, relative: adding.relative, source },
      () => undefined,
    );
    if (ok) adding = null;
  }

  async function saveUnion(kind: string, events: EventData[]) {
    if (!editingUnion) return;
    if (await run("update_family", { family: editingUnion.family_id, kind, events })) editingUnion = null;
  }


  let enlarged = $state<MediaInfo | null>(null);

  const p = $derived(card.person);
  const exclude = $derived([p.id]);
  const primary = $derived(card.names.find((n) => n.kind === "Primary") ?? card.names[0]);
  const otherNames = $derived(card.names.filter((n) => n !== primary));
  const titledName = $derived(
    primary
      ? [primary.prefix_title, primary.given, primary.surname, primary.suffix_title]
          .filter(Boolean)
          .join(" ")
      : "",
  );
  const notes = $derived(card.notes.filter((n) => n.kind !== "registry"));
  const registry = $derived(card.notes.filter((n) => n.kind === "registry"));
  const images = $derived(card.media.filter((m) => m.has_data && isImage(m)));
  const otherMedia = $derived(card.media.filter((m) => !(m.has_data && isImage(m))));

  function isImage(m: MediaInfo): boolean {
    return /^(jpe?g|png|gif|bmp|webp)$/i.test(m.file_type || "jpg");
  }

  function eventLine(e: CardEvent): string {
    return [e.date, e.place, e.description].filter(Boolean).join(", ");
  }

  function nameKind(kind: string): string {
    switch (kind) {
      case "Birth":
        return bySex(p.sex, "rozený", "rozená");
      case "Married":
        return "po sňatku";
      case "Nickname":
        return "přezdívka";
      default:
        return "jméno";
    }
  }
</script>

{#snippet events(list: CardEvent[])}
  <dl class="events">
    {#each list as e (e.id)}
      <dt>{eventLabel(e.kind)}</dt>
      <dd>
        {eventLine(e) || "—"}
        {#each e.details as d}
          <span class="detail">{detailLabel(d.kind)}: {d.value}</span>
        {/each}
      </dd>
    {/each}
  </dl>
{/snippet}

<div class="card">
  <section class="parents">
    {#if card.parents.length === 0}
      <div class="pair">
        <button class="placeholder add" onclick={() => startAdd("parent", "Přidat otce", "Male", maleSurname(familySurname()))}>+ Přidat otce</button>
        <button class="placeholder add" onclick={() => startAdd("parent", "Přidat matku", "Female", femaleSurname(familySurname()))}>+ Přidat matku</button>
      </div>
    {/if}
    {#each card.parents as fam (fam.family_id)}
      <div class="parent-family">
        {#if relationLabel(fam.relation)}
          <div class="label">{relationLabel(fam.relation)} rodina</div>
        {/if}
        <div class="pair">
          {#if fam.father}
            <PersonChip
              person={fam.father}
              {onselect}
              note="otec"
              large
              onremove={() => run("remove_partner", { family: fam.family_id, person: fam.father!.id })}
              removeTitle="Odpojit otce (osoba zůstane v rodokmenu)"
            />
          {:else}
            <button class="placeholder add" onclick={() => startAdd("parent", "Přidat otce", "Male", maleSurname(familySurname()))}>+ Přidat otce</button>
          {/if}
          {#if fam.mother}
            <PersonChip
              person={fam.mother}
              {onselect}
              note="matka"
              large
              onremove={() => run("remove_partner", { family: fam.family_id, person: fam.mother!.id })}
              removeTitle="Odpojit matku (osoba zůstane v rodokmenu)"
            />
          {:else}
            <button class="placeholder add" onclick={() => startAdd("parent", "Přidat matku", "Female", femaleSurname(familySurname()))}>+ Přidat matku</button>
          {/if}
        </div>
        {#if fam.siblings.length}
          <div class="label">Sourozenci</div>
          <div class="chips">
            {#each fam.siblings as s (s.id)}
              <PersonChip
                person={s}
                {onselect}
                onremove={() => run("remove_child", { family: fam.family_id, child: s.id })}
                removeTitle="Odpojit sourozence z rodiny"
              />
            {/each}
          </div>
        {/if}
        {#each [{ list: fam.paternal_half_siblings, note: "po otci" }, { list: fam.maternal_half_siblings, note: "po matce" }] as half (half.note)}
          {#if half.list.length}
            <div class="label">Nevlastní sourozenci {half.note}</div>
            <div class="chips">
              {#each half.list as s (s.id)}
                <PersonChip person={s} {onselect} />
              {/each}
            </div>
          {/if}
        {/each}
      </div>
    {/each}
    <div class="actions">
      <button class="link" onclick={() => startAdd("sibling", "Přidat sourozence", null, familySurname())}>+ Přidat sourozence</button>
      {#if card.parents[0]?.father && card.parents[0]?.mother}
        {@const fam = card.parents[0]}
        <button class="link" title="Sourozenec, který má společného jen otce" onclick={() => startAdd({ half_sibling: { parent: fam.father!.id } }, "Přidat nevlastního sourozence po otci", null, familySurname())}>+ Nevlastní po otci</button>
        <button class="link" title="Sourozenec, který má společnou jen matku" onclick={() => startAdd({ half_sibling: { parent: fam.mother!.id } }, "Přidat nevlastního sourozence po matce", null, "")}>+ Nevlastní po matce</button>
      {/if}
    </div>
  </section>

  <section class="person {p.sex}">
    <div class="portrait">
      {#if p.portrait}
        <img src={mediaUrl(p.portrait)} alt="Portrét" />
      {:else}
        <span class="initials">{(primary?.given?.[0] ?? "") + (primary?.surname?.[0] ?? "")}</span>
      {/if}
    </div>
    <div class="heading">
      <h1>{titledName || "(bez jména)"}</h1>
      {#each otherNames as n}
        <div class="muted">{nameKind(n.kind)} {[n.given, n.surname].filter(Boolean).join(" ")}</div>
      {/each}
      <div class="flags">
        {#if p.living}<span class="flag">žije</span>{/if}
        {#if card.locked}<span class="flag">uzamčeno</span>{/if}
        {#each card.groups as g}<span class="flag group">{g}</span>{/each}
      </div>
    </div>
    <div class="edit">
      <button onclick={() => (editing = cardToData(card))}>Upravit</button>
      <button onclick={() => (summary = { title: "Shrnutí osoby", family: null, file: p.name })} title="Shrnutí osoby jako text k uložení nebo tisku">Shrnutí</button>
      <button onclick={() => (kinTab = "kin")} title="Bratři, tety, bratranci, švagři… a vztah k jiné osobě">Příbuzní a vztahy</button>
      {#each featuresIn("person", true) as f (f.id)}
        <button onclick={() => onfeature?.(f)} title={f.title}>{f.label}</button>
      {/each}
    </div>
  </section>

  {#if card.events.length}
    <section>
      <h2>Události</h2>
      {@render events(card.events)}
    </section>
  {/if}

  <section>
    <h2>Partneři a děti</h2>

    {#each card.unions as u, i (u.family_id)}
      <div class="union">
        <div class="label">
          {card.unions.length > 1 ? `${i + 1}. ` : ""}{unionLabel(u.kind)}
          <button class="link" onclick={() => (editingUnion = u)}>upravit</button>
          <button class="link" onclick={() => (summary = { title: "Shrnutí svatby", family: u.family_id, file: `${p.name} a ${u.partner?.name ?? "partner"}` })}>shrnutí</button>
          {#if card.unions.length > 1}
            <button class="link order" disabled={i === 0} title="Posunout v pořadí partnerů nahoru" onclick={() => run("move_union", { person: p.id, family: u.family_id, delta: -1 })}>▲</button>
            <button class="link order" disabled={i === card.unions.length - 1} title="Posunout v pořadí partnerů dolů" onclick={() => run("move_union", { person: p.id, family: u.family_id, delta: 1 })}>▼</button>
          {/if}
        </div>
        {#if u.partner}
          <PersonChip
            person={u.partner}
            {onselect}
            large
            onremove={() => run("remove_partner", { family: u.family_id, person: u.partner!.id })}
            removeTitle="Odpojit partnera (osoba zůstane v rodokmenu)"
          />
        {:else}
          <div class="placeholder">Partner neznámý</div>
        {/if}
        {#if u.events.length}{@render events(u.events)}{/if}
        <div class="label">Děti{u.children.length ? ` (${u.children.length})` : ""}</div>
        <div class="chips">
          {#each u.children as c (c.id)}
            <PersonChip
              person={c}
              {onselect}
              onremove={() => run("remove_child", { family: u.family_id, child: c.id })}
              removeTitle="Odpojit dítě z rodiny"
            />
          {/each}
          <button class="placeholder add small-add" onclick={() => startAdd({ child: { family: u.family_id } }, "Přidat dítě", null, childSurname(u))}>+ Dítě</button>
        </div>
      </div>
    {/each}
    <div class="actions">
      <button class="link" onclick={() => startAdd("partner", "Přidat partnera", p.sex === "Male" ? "Female" : p.sex === "Female" ? "Male" : null)}>+ Přidat partnera</button>
      {#if card.unions.length === 0}
        <button class="link" onclick={() => startAdd({ child: { family: null } }, "Přidat dítě", null, childSurname(null))}>+ Přidat dítě</button>
      {/if}
    </div>
  </section>

  {#if card.attributes.length}
    <section>
      <h2>Další údaje</h2>
      <dl class="events">
        {#each card.attributes as a}
          <dt>{attributeLabel(a.kind, a.label)}</dt>
          <dd>
            {#if contactUrl(a.kind, a.value)}
              <a href={contactUrl(a.kind, a.value)} onclick={(e) => { e.preventDefault(); openUrl(contactUrl(a.kind, a.value)!).catch((err) => onerror(String(err))); }} title={a.kind === "email" ? "Napsat e-mail" : a.kind === "phone" ? "Zavolat" : "Otevřít v prohlížeči"}>{a.value}</a>
            {:else}{a.value}{/if}
          </dd>
        {/each}
      </dl>
    </section>
  {/if}

  {#if notes.length}
    <section>
      <h2>Poznámky</h2>
      {#each notes as n}<p class="note">{n.text}</p>{/each}
    </section>
  {/if}

  {#if registry.length}
    <section>
      <h2>Matriky</h2>
      {#each registry as n}<p class="note">{n.text}</p>{/each}
    </section>
  {/if}

  {#if card.media.length}
    <section>
      <h2>Fotky a dokumenty</h2>
      {#if images.length}
        <div class="gallery">
          {#each images as m (m.id)}
            <button class="thumb" onclick={() => (enlarged = m)} title={m.comment || m.title}>
              <img src={mediaUrl(m.id)} alt={m.title} loading="lazy" />
              <span>{[m.title, m.year].filter(Boolean).join(", ") || " "}</span>
            </button>
          {/each}
        </div>
      {/if}
      {#if otherMedia.length}
        <ul class="files">
          {#each otherMedia as m (m.id)}
            <li>
              {[m.title, m.year].filter(Boolean).join(", ") || "(bez názvu)"}
              {#if m.linked_path}<span class="muted small">odkaz na {m.linked_path}</span>{/if}
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}

  <p class="muted small">
    ID {mine?.ident ?? card.person.id} <button class="link" onclick={() => (identEdit = mine?.ident ?? "")}>změnit</button>{#if filledPct !== null}, vyplněno {filledPct} % důležitých údajů{/if}.
    {#if card.created_at || card.changed_at}
      {#if card.created_at}Zapsáno {new Date(card.created_at).toLocaleString("cs-CZ")}.{/if}
      {#if card.changed_at}Naposledy změněno {new Date(card.changed_at).toLocaleString("cs-CZ")}.{/if}
    {/if}
  </p>
</div>

{#if editing}
  <Modal title="Upravit osobu" onclose={() => (editing = null)} wide>
    <PersonEditor bind:data={editing} {customLabels} check={checkFor(p.id, null)} sexLock={card.unions.length ? "Pohlaví nejde změnit, osoba má partnera nebo děti. Nejdřív je odeberte." : null} />
    {#snippet footer()}
      <button class="danger" onclick={deletePerson}>Smazat osobu</button>
      <span style="flex: 1"></span>
      <button onclick={() => (editing = null)}>Zrušit</button>
      <button class="primary" onclick={saveEdit}>Uložit</button>
    {/snippet}
  </Modal>
{/if}

{#if adding}
  <RelativeDialog
    title={adding.title}
    initial={adding.initial}
    {people}
    {exclude}
    {customLabels}
    check={checkFor(null, adding.relative)}
    onsave={saveRelative}
    onclose={() => (adding = null)}
  />
{/if}

{#if editingUnion}
  <FamilyEditor union={editingUnion} onsave={saveUnion} onclose={() => (editingUnion = null)} />
{/if}

{#if enlarged}
  <div
    class="lightbox"
    role="presentation"
    onclick={() => (enlarged = null)}
    onkeydown={(e) => e.key === "Escape" && (enlarged = null)}
  >
    <figure>
      <img src={mediaUrl(enlarged.id)} alt={enlarged.title} />
      <figcaption>
        {[enlarged.title, enlarged.year].filter(Boolean).join(", ")}
        {#if enlarged.comment}<br /><span class="muted">{enlarged.comment}</span>{/if}
      </figcaption>
    </figure>
  </div>
{/if}

<svelte:window onkeydown={(e) => e.key === "Escape" && (enlarged = null)} />

{#if identEdit !== null}
  <Modal title="Změna identifikátoru" onclose={() => (identEdit = null)}>
    <!-- svelte-ignore a11y_autofocus -->
    <label>Identifikátor (ID) <input bind:value={identEdit} autofocus onkeydown={(e) => e.key === "Enter" && saveIdent()} /></label>
    <p class="muted small">Musí být v rodokmenu jedinečný. Prázdné pole vrátí výchozí číslo.</p>
    {#snippet footer()}
      <button onclick={() => (identEdit = null)}>Zrušit</button>
      <button class="primary" onclick={saveIdent}>Uložit</button>
    {/snippet}
  </Modal>
{/if}

{#if kinTab}
  <KinDialog person={p} {people} tab={kinTab} {onselect} {onsaveview} onclose={() => (kinTab = null)} />
{/if}

{#if summary}
  <SummaryDialog title={summary.title} person={p.id} family={summary.family} fileName={summary.file} onclose={() => (summary = null)} {onerror} />
{/if}

<style>
  .card { max-width: 52rem; display: flex; flex-direction: column; gap: 1.25rem; }
  section h2 { margin: 0 0 0.5rem; font-size: 0.95rem; font-weight: 600; }
  .label { font-size: 0.8rem; color: var(--muted); margin: 0.4rem 0 0.25rem; }
  .placeholder {
    padding: 0.5rem 0.7rem; border: 1px dashed var(--border); border-radius: 0.4rem;
    color: var(--muted); font-size: 0.85rem;
  }
  .add { cursor: pointer; background: transparent; text-align: left; font: inherit; font-size: 0.85rem; }
  .add:hover { border-color: var(--accent); color: var(--accent); }
  .small-add { padding: 0.35rem 0.6rem; }
  .actions { display: flex; gap: 1rem; }
  .link { border: none; background: transparent; color: var(--accent); padding: 0; font: inherit; font-size: 0.85rem; cursor: pointer; }
  .label .link { margin-left: 0.5rem; font-size: 0.8rem; }
  .edit { align-self: flex-start; margin-left: auto; display: flex; gap: 0.4rem; }
  .danger { color: #c0392b; }
  .parents { display: flex; flex-direction: column; gap: 0.75rem; }
  .pair { display: grid; grid-template-columns: 1fr 1fr; gap: 0.5rem; }
  .chips { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .person {
    display: flex; gap: 1rem; align-items: center; padding: 1rem;
    border: 1px solid var(--border); border-left: 4px solid #9aa1ab; border-radius: 0.6rem;
    background: var(--panel);
  }
  .person.Male { border-left-color: #4a86e8; }
  .person.Female { border-left-color: #e06c9f; }
  .portrait {
    flex: none; width: 6rem; height: 7.5rem; border-radius: 0.4rem; overflow: hidden;
    display: grid; place-items: center; background: color-mix(in srgb, var(--muted) 20%, transparent);
  }
  .portrait img { width: 100%; height: 100%; object-fit: cover; }
  .initials { font-size: 2rem; color: var(--muted); }
  h1 { margin: 0 0 0.25rem; font-size: 1.6rem; font-weight: 600; }
  .flags { display: flex; flex-wrap: wrap; gap: 0.3rem; margin-top: 0.4rem; }
  .flag {
    font-size: 0.75rem; padding: 0.1rem 0.45rem; border-radius: 1rem;
    background: color-mix(in srgb, var(--muted) 18%, transparent);
  }
  .flag.group { background: color-mix(in srgb, var(--accent) 18%, transparent); }
  .events { display: grid; grid-template-columns: max-content 1fr; gap: 0.25rem 1rem; margin: 0.25rem 0; }
  dt { color: var(--muted); }
  dd { margin: 0; }
  .detail { display: block; font-size: 0.85rem; color: var(--muted); }
  .union { padding: 0.5rem 0 0.75rem; border-bottom: 1px solid var(--border); }
  .union:last-child { border-bottom: none; }
  .note { white-space: pre-wrap; margin: 0 0 0.5rem; }
  .gallery { display: grid; grid-template-columns: repeat(auto-fill, minmax(8rem, 1fr)); gap: 0.6rem; }
  .thumb {
    display: flex; flex-direction: column; gap: 0.25rem; padding: 0.3rem; border: 1px solid var(--border);
    border-radius: 0.4rem; background: var(--panel); color: inherit; font: inherit; font-size: 0.8rem; cursor: zoom-in;
  }
  .thumb img { width: 100%; aspect-ratio: 4 / 3; object-fit: cover; border-radius: 0.25rem; }
  .files { margin: 0.5rem 0 0; padding-left: 1.2rem; }
  .files .small { margin-left: 0.5rem; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .order { padding: 0 0.2rem; font-size: 0.75rem; }
  .order:disabled { opacity: 0.3; cursor: default; }
  .lightbox {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.8); display: grid; place-items: center;
    z-index: 10; cursor: zoom-out;
  }
  .lightbox figure { margin: 0; max-width: 92vw; max-height: 92vh; text-align: center; color: #eee; }
  .lightbox img { max-width: 92vw; max-height: 82vh; object-fit: contain; }
</style>
