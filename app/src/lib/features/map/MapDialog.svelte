<script lang="ts">
  import { t } from "$lib/i18n";
  import { tx } from "./texts";
  // Mapa míst rodokmenu: kde se osoby narodily, žily, uzavřely sňatek a zemřely,
  // čáry stěhování. Výběr osob: celý rodokmen, předci či potomci vybrané osoby, skupina.
  import { invoke } from "@tauri-apps/api/core";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Modal from "$lib/Modal.svelte";
  import { eventLabel } from "$lib/labels";
  import type { UiError } from "$lib/types";
  import type { FeatureProps } from "../types";
  import MapView from "./MapView.svelte";
  import { KIND_GROUPS, type MapData, type MapPoint } from "./types";

  let { app, onclose }: FeatureProps = $props();

  type Who = "all" | "ancestors" | "descendants" | "family" | `group:${number}`;
  const KIND_KEYS = [...Object.keys(KIND_GROUPS), "other"];

  let who = $state<Who>("all");
  let groups = $state<{ id: number; name: string }[]>([]);
  let kinds = $state<Set<string>>(new Set(KIND_KEYS));
  let showPaths = $state(true);
  let online = $state(localStorage.getItem("mapOnline") !== "0");
  let data = $state<MapData | null>(null);
  let selected = $state<number | null>(null);
  let person = $state<number | null>(null);
  let error = $state("");
  let fitKey = $state(0);

  invoke<{ id: number; name: string }[]>("list_groups").then((g) => (groups = g)).catch(() => {});

  const points = $derived<MapPoint[]>(
    (data?.places ?? []).map((p) => ({
      id: p.id,
      name: p.name,
      lat: p.lat,
      lon: p.lon,
      count: p.events.length,
      inherited: p.inherited,
    })),
  );
  const paths = $derived(
    showPaths ? (data?.paths ?? []).map((p) => ({ ...p, highlight: p.person === person })) : [],
  );
  const place = $derived(data?.places.find((p) => p.id === selected) ?? null);
  const missingCount = $derived((data?.missing ?? []).reduce((n, m) => n + m[1], 0));

  async function persons(): Promise<number[] | null> {
    if (who === "all") return null;
    if (who.startsWith("group:")) return invoke<number[]>("group_members", { id: Number(who.slice(6)) });
    const me = app.selected;
    if (me === null) return null;
    const up = who === "descendants" ? [] : await invoke<number[]>("expand_selection", { ids: [me], how: "ancestors" });
    const down = who === "ancestors" ? [] : await invoke<number[]>("expand_selection", { ids: [me], how: "descendants" });
    return [...new Set([me, ...up, ...down])];
  }

  function kindList(): string[] | null {
    if (KIND_KEYS.every((k) => kinds.has(k))) return null;
    const grouped = new Set(Object.values(KIND_GROUPS).flat());
    const out = new Set<string>();
    for (const [k, list] of Object.entries(KIND_GROUPS)) if (kinds.has(k)) list.forEach((x) => out.add(x));
    if (kinds.has("other")) Object.keys(t().labels.events).filter((k) => !grouped.has(k)).forEach((k) => out.add(k));
    return [...out];
  }

  async function load() {
    error = "";
    try {
      data = await invoke<MapData>("map_data", { persons: await persons(), kinds: kindList() });
      if (selected !== null && !data.places.some((p) => p.id === selected)) selected = null;
      fitKey++;
    } catch (e) {
      error = (e as UiError)?.message ?? String(e);
    }
  }

  $effect(() => {
    void who;
    void kinds;
    void app.version;
    load();
  });

  function toggleKind(k: string) {
    const s = new Set(kinds);
    if (s.has(k)) s.delete(k);
    else s.add(k);
    kinds = s;
  }

  function setOnline(v: boolean) {
    online = v;
    localStorage.setItem("mapOnline", v ? "1" : "0");
  }

  function goTo(id: number) {
    onclose();
    app.go(id);
  }
</script>

<Modal title={tx().title} {onclose} wide>
  <div class="controls">
    <label>
      {tx().who}
      <select bind:value={who} aria-label={tx().who}>
        <option value="all">{tx().whoAll}</option>
        <option value="ancestors" disabled={app.selected === null}>{tx().whoAncestors}</option>
        <option value="descendants" disabled={app.selected === null}>{tx().whoDescendants}</option>
        <option value="family" disabled={app.selected === null}>{tx().whoFamily}</option>
        {#each groups as g (g.id)}<option value="group:{g.id}">{tx().whoGroup(g.name)}</option>{/each}
      </select>
    </label>
    {#each KIND_KEYS as k}
      <label class="check"><input type="checkbox" checked={kinds.has(k)} onchange={() => toggleKind(k)} /> {tx().kinds[k]}</label>
    {/each}
    <label class="check" title={tx().pathsTitle}><input type="checkbox" bind:checked={showPaths} /> {tx().paths}</label>
    <label class="check" title={tx().onlineTitle}>
      <input type="checkbox" checked={online} onchange={(e) => setOnline(e.currentTarget.checked)} /> {tx().online}
    </label>
  </div>
  <div class="body">
    <div class="mapbox">
      <MapView {points} {paths} {selected} {online} {fitKey} onselect={(id) => (selected = id)} />
    </div>
    <aside>
      {#if place}
        <h3>{place.name}</h3>
        {#if place.inherited}<p class="hint">{tx().inherited}</p>{/if}
        <ul class="events">
          {#each place.events as e}
            <li>
              <button
                class="link"
                class:active={person === e.person}
                title={tx().showPath}
                onclick={() => (person = person === e.person ? null : e.person)}
              >{e.name || "?"}</button>
              <span class="sub">{eventLabel(e.kind)}{e.year !== null ? ` ${e.year}` : ""}</span>
              <button class="go" title={tx().goTo} onclick={() => goTo(e.person)}>→</button>
            </li>
          {/each}
        </ul>
      {:else if data}
        <p>{tx().summary(data.places.length, data.paths.length)}</p>
        {#if data.places.length === 0}<p class="hint">{tx().empty}</p>{/if}
        {#if data.missing.length}
          <p class="hint">{tx().missing(missingCount)}</p>
          <ul class="missing">
            {#each data.missing.slice(0, 30) as [name, n]}<li>{name} <span class="sub">{n}×</span></li>{/each}
          </ul>
        {/if}
        <p class="hint">{tx().help}</p>
      {/if}
    </aside>
  </div>
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet footer()}
    {#if online}
      <button class="link osm" onclick={() => openUrl("https://www.openstreetmap.org/copyright")}>{tx().osm}</button>
      <span class="spacer"></span>
    {/if}
    <button onclick={onclose}>{t().common.close}</button>
  {/snippet}
</Modal>

<style>
  .controls { display: flex; flex-wrap: wrap; gap: 0.3rem 0.9rem; align-items: center; margin-bottom: 0.6rem; font-size: 0.9rem; }
  .check { color: var(--muted); }
  .body { display: grid; grid-template-columns: 1fr 15rem; gap: 0.75rem; height: min(60vh, 34rem); }
  .mapbox { min-width: 0; min-height: 0; }
  aside { overflow-y: auto; font-size: 0.9rem; }
  h3 { margin: 0 0 0.4rem; font-size: 1rem; }
  ul { list-style: none; margin: 0; padding: 0; }
  .events li { display: flex; gap: 0.35rem; align-items: baseline; padding: 0.1rem 0; }
  .link { border: none; background: transparent; padding: 0; color: var(--accent, inherit); text-decoration: underline; text-align: left; }
  .link.active { font-weight: 600; }
  .go { border: none; background: transparent; padding: 0 0.2rem; margin-left: auto; }
  .sub, .hint { color: var(--muted); font-size: 0.8rem; }
  .missing li { font-size: 0.85rem; }
  .spacer { flex: 1; }
  .osm { font-size: 0.8rem; }
  .error { color: var(--danger); }
</style>
