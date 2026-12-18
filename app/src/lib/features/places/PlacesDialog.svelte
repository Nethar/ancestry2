<script lang="ts">
  import { t } from "$lib/i18n";
  import { tx } from "./texts";
  // Správa míst: údaje místa (druh, nadřazené místo, souřadnice, další názvy),
  // sloučení variant téhož místa a mazání nepoužitých míst. Každá změna je krok
  // historie, jde tedy vrátit tlačítkem Zpět.
  import { invoke } from "@tauri-apps/api/core";
  import { tick, untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import { eventLabel } from "$lib/labels";
  import type { Edited, UiError } from "$lib/types";
  import type { FeatureProps } from "../types";
  import { fold } from "../search/api";
  import { formatCoords, parseCoords } from "./coords";
  import { mapyUrl } from "./mapy";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import {
    PLACE_KINDS,
    type CoordinateProposal,
    type GazetteerHit,
    type PlaceData,
    type PlaceInfo,
    type PlaceUse,
  } from "./types";

  let {
    app,
    onclose,
    focusName = null,
    onlyMissing = false,
  }: FeatureProps & {
    /** Otevře rovnou místo tohoto jména (z mapy: místo bez souřadnic). */
    focusName?: string | null;
    /** Seznam hned zúžený na místa bez souřadnic. */
    onlyMissing?: boolean;
  } = $props();

  /** Nejvýš tolik míst se vykreslí v seznamu (zbytek najde hledání). */
  const LIST_LIMIT = 400;

  let places = $state<PlaceInfo[]>([]);
  let variants = $state<number[][]>([]);
  let current = $state<number | null>(null);
  let query = $state("");
  let onlyVariants = $state(false);
  let noCoords = $state(untrack(() => onlyMissing));
  let error = $state("");

  // formulář vybraného místa
  let form = $state<PlaceData>(empty());
  let parentName = $state("");
  let coordsText = $state("");
  let uses = $state<PlaceUse[]>([]);
  let mergeChecked = $state<Set<number>>(new Set());
  let mergeName = $state("");
  // seznam obcí (souřadnice bez internetu)
  let hits = $state<GazetteerHit[] | null>(null);
  let proposals = $state<CoordinateProposal[] | null>(null);
  let accepted = $state<Set<number>>(new Set());

  const byId = $derived(new Map(places.map((p) => [p.id, p])));
  const place = $derived(current === null ? null : (byId.get(current) ?? null));
  const variantOf = $derived.by(() => {
    const m = new Map<number, number[]>();
    for (const g of variants) for (const id of g) m.set(id, g);
    return m;
  });
  const filtered = $derived.by(() => {
    const q = fold(query.trim());
    return places.filter(
      (p) =>
        (!q ||
          fold(p.data.name).includes(q) ||
          p.data.names.some((n) => fold(n.name).includes(q))) &&
        (!onlyVariants || variantOf.has(p.id)) &&
        (!noCoords || p.data.lat === null),
    );
  });
  /** Při „jen variantách“ drží varianty téhož místa pohromadě. */
  const shown = $derived.by(() => {
    if (!onlyVariants) return filtered;
    const ids = new Set(filtered.map((p) => p.id));
    return variants.flat().filter((id) => ids.has(id)).map((id) => byId.get(id)!);
  });
  const coords = $derived(parseCoords(coordsText));
  const coordsBad = $derived(coordsText.trim() !== "" && coords === null);
  const ownVariants = $derived(
    current === null ? [] : (variantOf.get(current) ?? []).filter((id) => id !== current),
  );
  const mergeExtra = $derived.by(() => {
    const name = mergeName.trim();
    if (!name) return null;
    const p = places.find((x) => x.data.name === name);
    return p && p.id !== current ? p : null;
  });

  function empty(): PlaceData {
    return { name: "", kind: "", lat: null, lon: null, parent: null, note: "", names: [] };
  }

  function errorText(e: unknown) {
    return (e as UiError)?.message ?? String(e);
  }

  async function reload() {
    try {
      [places, variants] = await Promise.all([
        invoke<PlaceInfo[]>("places_overview"),
        invoke<number[][]>("place_variants"),
      ]);
      if (current !== null && !byId.has(current)) current = null;
      const focus = untrack(() => focusName);
      const first = current === null && focus ? places.find((p) => p.data.name === focus) : undefined;
      await select(current ?? first?.id ?? places[0]?.id ?? null);
      if (first) {
        await tick();
        document.querySelector(".list button.active")?.scrollIntoView({ block: "nearest" });
      }
    } catch (e) {
      error = errorText(e);
    }
  }
  reload();

  async function select(id: number | null) {
    current = id;
    hits = null;
    error = "";
    mergeChecked = new Set();
    mergeName = "";
    const p = id === null ? null : byId.get(id);
    form = p ? structuredClone($state.snapshot(p.data)) : empty();
    parentName = p?.data.parent != null ? (byId.get(p.data.parent)?.data.name ?? "") : "";
    coordsText = p ? formatCoords(p.data.lat, p.data.lon) : "";
    uses = id === null ? [] : await invoke<PlaceUse[]>("place_uses", { place: id }).catch(() => []);
  }

  /** Provede úpravu v jádře a promítne ji do okna; vrátí nový přehled míst. */
  async function run(cmd: string, args: Record<string, unknown>, done: string) {
    error = "";
    try {
      const edited = await invoke<Edited<PlaceInfo[]>>(cmd, args);
      app.applyEdited(edited);
      places = edited.value;
      variants = await invoke<number[][]>("place_variants");
      app.notify(done);
      return true;
    } catch (e) {
      error = errorText(e);
      return false;
    }
  }

  async function save() {
    if (current === null) return;
    if (coordsBad) {
      error = tx().coordsBad;
      return;
    }
    let parent: number | null = null;
    const pname = parentName.trim();
    if (pname) {
      const found = places.find((p) => p.data.name === pname);
      if (found) parent = found.id;
      else {
        if (!(await run("place_add", { data: { ...empty(), name: pname } }, tx().saved))) return;
        parent = places.find((p) => p.data.name === pname)?.id ?? null;
      }
    }
    const data: PlaceData = {
      ...$state.snapshot(form),
      parent,
      lat: coords?.lat ?? null,
      lon: coords?.lon ?? null,
      names: form.names.filter((n) => n.name.trim()),
    };
    const id = current;
    if (await run("place_update", { id, data }, tx().saved)) select(id);
  }

  async function addPlace() {
    const base = tx().newPlaceName;
    let name = base;
    for (let i = 2; places.some((p) => p.data.name === name); i++) name = `${base} ${i}`;
    if (await run("place_add", { data: { ...empty(), name } }, tx().saved)) {
      query = "";
      onlyVariants = false;
      noCoords = false;
      select(places.find((p) => p.data.name === name)?.id ?? null);
    }
  }

  async function merge() {
    if (current === null) return;
    const others = [...mergeChecked];
    if (mergeExtra) others.push(mergeExtra.id);
    const id = current;
    if (others.length && (await run("place_merge", { target: id, others }, tx().merged))) select(id);
  }

  async function remove() {
    if (current === null) return;
    if (await run("place_delete", { id: current }, tx().deleted)) select(places[0]?.id ?? null);
  }

  function toggle(id: number) {
    const s = new Set(mergeChecked);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    mergeChecked = s;
  }

  function year(v: string): number | null {
    const n = parseInt(v, 10);
    return Number.isFinite(n) ? n : null;
  }

  async function findCoords() {
    const parents = place?.parents ?? [];
    hits = await invoke<GazetteerHit[]>("place_lookup", { query: [form.name, ...parents].join(", ") }).catch(() => []);
  }

  function useHit(hit: GazetteerHit) {
    coordsText = formatCoords(hit.lat, hit.lon);
    if (!form.kind) form.kind = hit.kind;
    const known = new Set([form.name, ...form.names.map((n) => n.name)]);
    for (const n of hit.names) if (!known.has(n.name)) form.names.push({ ...n });
    if (hit.name !== form.name && !known.has(hit.name)) form.names.push({ name: hit.name, lang: "", from_year: null, to_year: null });
    hits = null;
  }

  function hitArea(hit: GazetteerHit) {
    return [hit.district, hit.region, hit.country].filter(Boolean).join(", ");
  }

  async function openProposals() {
    error = "";
    try {
      proposals = await invoke<CoordinateProposal[]>("place_coord_proposals");
      accepted = new Set(proposals.filter((p) => !p.ambiguous).map((p) => p.place));
    } catch (e) {
      error = errorText(e);
    }
  }

  function toggleProposal(id: number) {
    const s = new Set(accepted);
    if (s.has(id)) s.delete(id);
    else s.add(id);
    accepted = s;
  }

  async function applyProposals() {
    const items = (proposals ?? [])
      .filter((p) => accepted.has(p.place))
      .map((p) => [p.place, p.hit.lat, p.hit.lon, p.hit.kind]);
    if (items.length && (await run("place_set_coords", { items }, tx().coordsAdded))) {
      await openProposals();
      select(current);
    }
  }

  function openMapy() {
    if (!place) return;
    const c = parseCoords(coordsText);
    const [lat, lon] = c ? [c.lat, c.lon] : [null, null];
    openUrl(mapyUrl({ name: form.name.trim() || place.data.name, lat, lon, parents: place.parents })).catch(
      (e) => (error = String(e)),
    );
  }

  function goTo(id: number) {
    onclose();
    app.go(id);
  }
</script>

<Modal title={tx().title} {onclose} wide>
  <div class="layout">
    <section class="list">
      <input type="search" placeholder={tx().filter} bind:value={query} aria-label={tx().filter} />
      <label title={tx().onlyVariantsTitle}><input type="checkbox" bind:checked={onlyVariants} /> {tx().onlyVariants}</label>
      <label><input type="checkbox" bind:checked={noCoords} /> {tx().noCoords}</label>
      <ul role="listbox" aria-label={tx().title}>
        {#each shown.slice(0, LIST_LIMIT) as p (p.id)}
          <li>
            <button
              class:active={p.id === current}
              class:variant={onlyVariants && variants.some((g) => g[0] === p.id)}
              role="option"
              aria-selected={p.id === current}
              onclick={() => select(p.id)}
            >
              <span class="name">{p.data.name}</span>
              {#if p.data.lat !== null}<span class="pin" title={tx().hasCoords}>⌖</span>{/if}
              <span class="n" title={tx().usesTitle}>{p.events}×</span>
            </button>
          </li>
        {/each}
      </ul>
      <div class="count">{tx().count(shown.length)}</div>
      <button onclick={addPlace}>{tx().newPlace}</button>
      <button title={tx().fillCoordsTitle} onclick={openProposals}>{tx().fillCoords}</button>
    </section>

    <section class="detail">
      {#if proposals}
        <button class="link" onclick={() => (proposals = null)}>{tx().back}</button>
        <h3>{tx().proposalsTitle}</h3>
        {#if proposals.length}
          <p class="hint">{tx().proposalsHint}</p>
          <table class="proposals">
            <tbody>
              {#each proposals as p (p.place)}
                <tr class:unsure={p.ambiguous}>
                  <td><input type="checkbox" checked={accepted.has(p.place)} onchange={() => toggleProposal(p.place)} aria-label={p.place_name} /></td>
                  <td>{p.place_name} <span class="n">{p.events}×</span></td>
                  <td>
                    {p.hit.name} <span class="sub">{hitArea(p.hit)}</span>
                    {#if p.ambiguous}<span class="sub warn">({tx().ambiguous})</span>{/if}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
          <button class="primary" disabled={accepted.size === 0} onclick={applyProposals}>{tx().applyCoords(accepted.size)}</button>
        {:else}
          <p class="hint">{tx().proposalsNone}</p>
        {/if}
        <p class="sub">{tx().source}</p>
      {:else if !place}
        <p class="hint">{tx().nothingSelected}</p>
      {:else}
        <div class="grid">
          <label for="place-name">{tx().name}</label>
          <input id="place-name" bind:value={form.name} title={tx().nameHint} />
          <label for="place-kind">{tx().kind}</label>
          <select id="place-kind" bind:value={form.kind}>
            <option value="">—</option>
            {#each PLACE_KINDS as k}<option value={k}>{tx().kinds[k]}</option>{/each}
          </select>
          <label for="place-parent">{tx().parent}</label>
          <div>
            <input id="place-parent" list="place-parents" bind:value={parentName} title={tx().parentHint} />
            {#if place.parents.length}<div class="sub">{place.parents.join(" › ")}</div>{/if}
          </div>
          <label for="place-coords">{tx().coords}</label>
          <div>
            <div class="row">
              <input
                id="place-coords"
                bind:value={coordsText}
                placeholder={tx().coordsPlaceholder}
                title={tx().coordsHint}
                class:bad={coordsBad}
              />
              <button title={tx().findTitle} onclick={findCoords}>{tx().find}</button>
              <button title={tx().mapy} onclick={openMapy}>mapy.com</button>
            </div>
            <div class="sub">{coordsBad ? tx().coordsBad : tx().coordsHint}</div>
            {#if hits}
              {#if hits.length}
                <ul class="hits">
                  {#each hits as hit}
                    <li><button class="link" onclick={() => useHit(hit)}>{hit.name}</button> <span class="sub">{hitArea(hit)}</span></li>
                  {/each}
                </ul>
              {:else}
                <div class="sub">{tx().noHits}</div>
              {/if}
              <div class="sub">{tx().source}</div>
            {/if}
          </div>
          <label for="place-note">{tx().note}</label>
          <textarea id="place-note" rows="2" bind:value={form.note}></textarea>
        </div>
        <datalist id="place-parents">
          {#each places as p (p.id)}{#if p.id !== current}<option value={p.data.name}></option>{/if}{/each}
        </datalist>

        <h3>{tx().names}</h3>
        <p class="hint">{tx().namesHint}</p>
        {#if form.names.length}
          <table class="names">
            <thead>
              <tr><th>{tx().altName}</th><th>{tx().lang}</th><th>{tx().fromYear}</th><th>{tx().toYear}</th><th></th></tr>
            </thead>
            <tbody>
              {#each form.names as n, i}
                <tr>
                  <td><input bind:value={n.name} aria-label={tx().altName} /></td>
                  <td><input class="lang" bind:value={n.lang} placeholder={tx().langPlaceholder} aria-label={tx().lang} /></td>
                  <td>
                    <input class="year" inputmode="numeric" value={n.from_year ?? ""} aria-label={tx().fromYear}
                      oninput={(e) => (n.from_year = year(e.currentTarget.value))} />
                  </td>
                  <td>
                    <input class="year" inputmode="numeric" value={n.to_year ?? ""} aria-label={tx().toYear}
                      oninput={(e) => (n.to_year = year(e.currentTarget.value))} />
                  </td>
                  <td><button class="x" title={tx().removeName} onclick={() => form.names.splice(i, 1)}>✕</button></td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
        <button onclick={() => form.names.push({ name: "", lang: "", from_year: null, to_year: null })}>{tx().addName}</button>

        <h3>{tx().variants}</h3>
        {#if ownVariants.length}
          <p class="hint">{tx().variantsHint}</p>
          {#each ownVariants as id (id)}
            {@const v = byId.get(id)}
            {#if v}
              <label class="check">
                <input type="checkbox" checked={mergeChecked.has(id)} onchange={() => toggle(id)} />
                {v.data.name} <span class="n">{v.events}×</span>
              </label>
            {/if}
          {/each}
        {/if}
        <div class="merge">
          <input list="place-parents" bind:value={mergeName} placeholder={tx().mergeWithPlaceholder}
            aria-label={tx().mergeWith} title={tx().mergeWith} />
          <button
            disabled={mergeChecked.size + (mergeExtra ? 1 : 0) === 0}
            onclick={merge}
          >{tx().merge(mergeChecked.size + (mergeExtra ? 1 : 0))}</button>
        </div>

        <h3>{tx().usedBy}</h3>
        {#if uses.length}
          <ul class="uses">
            {#each uses as u}
              <li>
                <button class="link" onclick={() => goTo(u.person)}>{u.name || "?"}</button>
                <span class="sub">{eventLabel(u.kind)}{u.date ? ` ${u.date}` : ""}{u.place ? ` · ${u.place}` : ""}</span>
              </li>
            {/each}
          </ul>
        {:else}
          <p class="hint">{tx().unused}</p>
        {/if}
      {/if}
    </section>
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet footer()}
    {#if place}
      <button class="danger" disabled={place.events > 0} title={tx().deleteTitle} onclick={remove}>{tx().deletePlace}</button>
      <span class="spacer"></span>
    {/if}
    <button onclick={onclose}>{t().common.close}</button>
    {#if place}<button class="primary" onclick={save}>{t().common.save}</button>{/if}
  {/snippet}
</Modal>

<style>
  .layout { display: grid; grid-template-columns: 16rem 1fr; gap: 1rem; min-height: 26rem; }
  .list { display: flex; flex-direction: column; gap: 0.35rem; min-width: 0; }
  .list label { font-size: 0.85rem; color: var(--muted); }
  ul { list-style: none; margin: 0; padding: 0; }
  .list ul { flex: 1; overflow-y: auto; max-height: 24rem; border: 1px solid var(--border); border-radius: 0.4rem; }
  .list li button {
    display: flex; width: 100%; gap: 0.4rem; align-items: baseline; text-align: left;
    border: none; border-radius: 0; background: transparent; padding: 0.25rem 0.5rem;
  }
  .list li button.active { background: var(--accent-soft, rgb(0 0 0 / 0.08)); font-weight: 600; }
  .list li button.variant { border-top: 1px solid var(--border); }
  .name { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .n, .sub, .count { color: var(--muted); font-size: 0.8rem; }
  .pin { color: var(--muted); }
  .detail { min-width: 0; }
  .grid { display: grid; grid-template-columns: auto 1fr; gap: 0.4rem 0.75rem; align-items: start; }
  .grid > label { padding-top: 0.3rem; color: var(--muted); font-size: 0.9rem; }
  .grid input, .grid select, .grid textarea { width: 100%; box-sizing: border-box; }
  input.bad { border-color: var(--danger); }
  h3 { font-size: 0.95rem; margin: 1rem 0 0.3rem; }
  .hint { margin: 0 0 0.4rem; color: var(--muted); font-size: 0.85rem; }
  table.names { border-collapse: collapse; margin-bottom: 0.4rem; }
  table.names th { text-align: left; font-weight: normal; color: var(--muted); font-size: 0.8rem; }
  table.names td { padding: 0.1rem 0.2rem 0.1rem 0; }
  .lang { width: 3.5rem; }
  .year { width: 4.5rem; }
  .x { border: none; background: transparent; }
  .check { display: block; font-size: 0.9rem; }
  .merge { display: flex; gap: 0.4rem; margin-top: 0.4rem; }
  .merge input { flex: 1; }
  .uses li { display: flex; gap: 0.5rem; align-items: baseline; }
  .link { border: none; background: transparent; padding: 0; color: var(--accent, inherit); text-decoration: underline; }
  .spacer { flex: 1; }
  .danger:not(:disabled) { color: var(--danger); }
  .row { display: flex; gap: 0.4rem; }
  .row input { flex: 1; }
  .hits { margin: 0.3rem 0; }
  .hits li { padding: 0.1rem 0; }
  table.proposals { border-collapse: collapse; margin: 0.4rem 0; width: 100%; }
  table.proposals td { padding: 0.15rem 0.4rem 0.15rem 0; vertical-align: baseline; font-size: 0.9rem; }
  tr.unsure td { color: var(--muted); }
  .warn { color: #b45309; }
  .error { color: var(--danger); }
</style>
