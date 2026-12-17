<script lang="ts">
  // Karta osoby: nahoře rodiče a sourozenci, uprostřed osoba a její údaje,
  // dole partneři a děti. Každý příbuzný je odkaz na svou kartu.
  import PersonChip from "./PersonChip.svelte";
  import {
    attributeLabel,
    bySex,
    detailLabel,
    eventLabel,
    mediaUrl,
    relationLabel,
    unionLabel,
  } from "./labels";
  import type { CardEvent, MediaInfo, PersonCard } from "./types";

  let { card, onselect }: { card: PersonCard; onselect: (id: number) => void } = $props();

  let enlarged = $state<MediaInfo | null>(null);

  const p = $derived(card.person);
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
      <div class="placeholder">Rodiče nejsou zadáni</div>
    {/if}
    {#each card.parents as fam (fam.family_id)}
      <div class="parent-family">
        {#if relationLabel(fam.relation)}
          <div class="label">{relationLabel(fam.relation)} rodina</div>
        {/if}
        <div class="pair">
          {#if fam.father}
            <PersonChip person={fam.father} {onselect} note="otec" large />
          {:else}
            <div class="placeholder">Otec neznámý</div>
          {/if}
          {#if fam.mother}
            <PersonChip person={fam.mother} {onselect} note="matka" large />
          {:else}
            <div class="placeholder">Matka neznámá</div>
          {/if}
        </div>
        {#if fam.siblings.length}
          <div class="label">Sourozenci</div>
          <div class="chips">
            {#each fam.siblings as s (s.id)}<PersonChip person={s} {onselect} />{/each}
          </div>
        {/if}
      </div>
    {/each}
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
  </section>

  {#if card.events.length}
    <section>
      <h2>Události</h2>
      {@render events(card.events)}
    </section>
  {/if}

  <section>
    <h2>Partneři a děti</h2>
    {#if card.unions.length === 0}
      <div class="placeholder">Žádný partner ani děti</div>
    {/if}
    {#each card.unions as u, i (u.family_id)}
      <div class="union">
        <div class="label">
          {card.unions.length > 1 ? `${i + 1}. ` : ""}{unionLabel(u.kind)}
        </div>
        {#if u.partner}
          <PersonChip person={u.partner} {onselect} large />
        {:else}
          <div class="placeholder">Partner neznámý</div>
        {/if}
        {#if u.events.length}{@render events(u.events)}{/if}
        {#if u.children.length}
          <div class="label">Děti ({u.children.length})</div>
          <div class="chips">
            {#each u.children as c (c.id)}<PersonChip person={c} {onselect} />{/each}
          </div>
        {/if}
      </div>
    {/each}
  </section>

  {#if card.attributes.length}
    <section>
      <h2>Další údaje</h2>
      <dl class="events">
        {#each card.attributes as a}
          <dt>{attributeLabel(a.kind, a.label)}</dt>
          <dd>{a.value}</dd>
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

  {#if card.created_at || card.changed_at}
    <p class="muted small">
      {#if card.created_at}Zapsáno {new Date(card.created_at).toLocaleString("cs-CZ")}.{/if}
      {#if card.changed_at}Naposledy změněno {new Date(card.changed_at).toLocaleString("cs-CZ")}.{/if}
    </p>
  {/if}
</div>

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

<style>
  .card { max-width: 52rem; display: flex; flex-direction: column; gap: 1.25rem; }
  section h2 { margin: 0 0 0.5rem; font-size: 0.95rem; font-weight: 600; }
  .label { font-size: 0.8rem; color: var(--muted); margin: 0.4rem 0 0.25rem; }
  .placeholder {
    padding: 0.5rem 0.7rem; border: 1px dashed var(--border); border-radius: 0.4rem;
    color: var(--muted); font-size: 0.85rem;
  }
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
  .lightbox {
    position: fixed; inset: 0; background: rgb(0 0 0 / 0.8); display: grid; place-items: center;
    z-index: 10; cursor: zoom-out;
  }
  .lightbox figure { margin: 0; max-width: 92vw; max-height: 92vh; text-align: center; color: #eee; }
  .lightbox img { max-width: 92vw; max-height: 82vh; object-fit: contain; }
</style>
