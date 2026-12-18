<script lang="ts" module>
  /** Kam byla osa posunutá při posledním přechodu na osobu (do zavření programu). */
  let remembered: { left: number; top: number } | null = null;
</script>

<script lang="ts">
  // Časová osa: životy osob jako úsečky narození–úmrtí, seřazené po rodinách,
  // spojnice rodičů a sňatků, historické události v pozadí, tisk a export.
  import { invoke } from "@tauri-apps/api/core";
  import { save } from "@tauri-apps/plugin-dialog";
  import Modal from "$lib/Modal.svelte";
  import { t } from "$lib/i18n";
  import type { UiError } from "$lib/types";
  import type { FeatureProps } from "../types";
  import HistoryDialog from "./HistoryDialog.svelte";
  import { DEFAULT_EVENTS, loadStored, parseYear } from "./history";
  import { tx } from "./texts";
  import { timelineSvg, type Backdrop } from "./timelineSvg";
  import type { TimelineData } from "./types";

  let { app, onclose }: FeatureProps = $props();

  type Who = "all" | "ancestors" | "descendants" | "family" | `group:${number}`;
  type Mode = "fit" | "tiled" | "poster";
  const ZOOMS = [1, 1.5, 2, 3, 4, 6, 8, 12, 16, 24, 32];

  const saved = JSON.parse(localStorage.getItem("timeline") ?? "{}");
  // výchozí výběr podle osoby vybrané při otevření okna
  // svelte-ignore state_referenced_locally
  let who = $state<Who>(app.selected === null ? "all" : "family");
  let zoom = $state<number>(ZOOMS.includes(saved.zoom) ? saved.zoom : 6);
  let rowH = $state<number>(Number(saved.rowH) >= 10 && Number(saved.rowH) <= 32 ? Number(saved.rowH) : 18);
  let showHistory = $state<boolean>(saved.history ?? true);
  let mode = $state<Mode>(saved.mode ?? "tiled");
  let groups = $state<{ id: number; name: string }[]>([]);
  let data = $state<TimelineData | null>(null);
  let error = $state("");
  let busy = $state(false);
  let editing = $state(false);
  let eventsKey = $state(0);

  $effect(() => {
    localStorage.setItem("timeline", JSON.stringify({ zoom, rowH, history: showHistory, mode }));
  });

  invoke<{ id: number; name: string }[]>("list_groups").then((g) => (groups = g)).catch(() => {});

  async function persons(): Promise<number[] | null> {
    if (who === "all") return null;
    if (who.startsWith("group:")) return invoke<number[]>("group_members", { id: Number(who.slice(6)) });
    const me = app.selected;
    if (me === null) return null;
    const up = who === "descendants" ? [] : await invoke<number[]>("expand_selection", { ids: [me], how: "ancestors" });
    const down = who === "ancestors" ? [] : await invoke<number[]>("expand_selection", { ids: [me], how: "descendants" });
    return [...new Set([me, ...up, ...down])];
  }

  async function load() {
    error = "";
    try {
      data = await invoke<TimelineData>("timeline_data", { persons: await persons() });
    } catch (e) {
      error = (e as UiError)?.message ?? String(e);
    }
  }

  $effect(() => {
    void who;
    void app.version;
    load();
  });

  const events = $derived.by<Backdrop[]>(() => {
    void eventsKey;
    if (!showHistory) return [];
    const st = loadStored();
    const all = [
      ...DEFAULT_EVENTS.filter((e) => !st.off.includes(e.id)).map((e) => ({ ...e, name: tx().events[e.id] ?? e.id })),
      ...st.custom,
    ];
    const out: Backdrop[] = [];
    for (const e of all) {
      const from = parseYear(e.from);
      if (from === null || !e.name.trim()) continue;
      const to = e.to.trim() ? parseYear(e.to, true) : null;
      out.push({ from, to: to !== null && to > from ? to : null, name: e.name, color: e.color || "#64748b" });
    }
    return out;
  });

  function render(title?: string) {
    if (!data || data.persons.length === 0) return null;
    return timelineSvg(data, {
      pxPerYear: zoom,
      rowH,
      events,
      title,
      marriageLabel: tx().marriage,
      estimated: tx().estimated,
    });
  }

  const view = $derived(render());

  function zoomBy(dir: 1 | -1) {
    const i = ZOOMS.indexOf(zoom);
    zoom = ZOOMS[Math.min(ZOOMS.length - 1, Math.max(0, i + dir))];
  }

  // po přechodu na osobu se okno zavře; při dalším otevření bude osa tam, kde byla
  let scroller = $state<HTMLDivElement | null>(null);
  let restore = remembered;
  $effect(() => {
    if (!view || !scroller || !restore) return;
    scroller.scrollTo(restore.left, restore.top);
    restore = null;
  });

  function onclick(e: MouseEvent) {
    const g = (e.target as Element).closest?.("[data-id]");
    if (!g) return;
    if (scroller) remembered = { left: scroller.scrollLeft, top: scroller.scrollTop };
    onclose();
    app.go(Number(g.getAttribute("data-id")));
  }

  function options() {
    return {
      paper: "A4",
      orientation: "auto",
      layout: mode === "fit" ? "fit" : mode === "tiled" ? { tiled: { scale: 0.6 } } : { poster: { scale: 1 } },
      margin_mm: 10,
      title: "",
    };
  }

  async function run(action: () => Promise<void>) {
    busy = true;
    error = "";
    try {
      await action();
    } catch (e) {
      error = (e as UiError)?.message ?? String(e);
    } finally {
      busy = false;
    }
  }

  const printTitle = () => `${tx().title}${app.tree?.name ? ` – ${app.tree.name}` : ""}`;

  const print = () =>
    run(async () => {
      const r = render(printTitle());
      if (r) await invoke("print_svg", { svg: r.svg, options: options() });
    });

  const exportAs = (format: "pdf" | "png") =>
    run(async () => {
      const r = render(printTitle());
      if (!r) return;
      const path = await save({
        defaultPath: `${tx().fileName}.${format}`,
        filters: [{ name: format === "pdf" ? tx().pdfFilter : tx().pngFilter, extensions: [format] }],
      });
      if (!path) return;
      await invoke("export_svg", { svg: r.svg, format, options: options(), pngScale: 2, path });
    });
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
    <span class="zoom">
      <button onclick={() => zoomBy(-1)} title={tx().zoomOut} aria-label={tx().zoomOut} disabled={zoom === ZOOMS[0]}>−</button>
      <button onclick={() => zoomBy(1)} title={tx().zoomIn} aria-label={tx().zoomIn} disabled={zoom === ZOOMS[ZOOMS.length - 1]}>+</button>
    </span>
    <label title={tx().rows}>
      {tx().rows}
      <input type="range" min="10" max="32" bind:value={rowH} aria-label={tx().rows} />
    </label>
    <label class="check" title={tx().historyTitle}><input type="checkbox" bind:checked={showHistory} /> {tx().history}</label>
    <button onclick={() => (editing = true)}>{tx().editHistory}</button>
  </div>
  <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
  <div class="scroll" {onclick} bind:this={scroller}>
    {#if view}
      {@html view.svg}
    {:else if data}
      <p class="hint">{tx().empty}</p>
    {/if}
  </div>
  {#if data}
    <p class="hint">
      {tx().legend}
      {#if data.skipped}{tx().skipped(data.skipped)}{/if}
    </p>
  {/if}
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet footer()}
    <select bind:value={mode} aria-label={t().tree.layout} title={t().tree.layout}>
      <option value="fit">{t().tree.onePage}</option>
      <option value="tiled">{t().tree.tiled}</option>
      <option value="poster">{t().tree.poster}</option>
    </select>
    <button onclick={print} disabled={busy || !view}>{tx().print}</button>
    <button onclick={() => exportAs("pdf")} disabled={busy || !view}>{tx().pdf}</button>
    <button onclick={() => exportAs("png")} disabled={busy || !view}>{tx().png}</button>
    <span class="spacer"></span>
    <button onclick={onclose}>{t().common.close}</button>
  {/snippet}
</Modal>

{#if editing}
  <HistoryDialog onclose={() => (editing = false)} onchange={() => eventsKey++} />
{/if}

<style>
  .controls { display: flex; flex-wrap: wrap; gap: 0.3rem 0.9rem; align-items: center; margin-bottom: 0.6rem; font-size: 0.9rem; }
  .zoom button { min-width: 2rem; }
  .check { color: var(--muted); }
  .scroll { overflow: auto; height: min(62vh, 36rem); border: 1px solid var(--border, #d1d5db); border-radius: 4px; background: #fff; }
  .scroll :global(.person) { cursor: pointer; }
  .scroll :global(.person:hover rect:first-of-type) { fill-opacity: 0.05; }
  .hint { color: var(--muted); font-size: 0.8rem; margin: 0.4rem 0 0; }
  .spacer { flex: 1; }
  .error { color: var(--danger); }
</style>
