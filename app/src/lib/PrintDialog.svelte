<script lang="ts">
  // Tisk a export stromu: PDF na jednu stránku, na více stránek k slepení
  // nebo jako plakát; obrázek PNG nebo vektorové SVG.
  import { invoke } from "@tauri-apps/api/core";
  import { save } from "@tauri-apps/plugin-dialog";
  import Modal from "./Modal.svelte";
  import type { Layout } from "./treeLayout";
  import { treeSvg } from "./treeSvg";

  let {
    layout,
    defaultTitle,
    onclose,
  }: { layout: Layout; defaultTitle: string; onclose: () => void } = $props();

  type Paper = "A4" | "A3" | "A5" | "Letter";
  type Orientation = "auto" | "portrait" | "landscape";
  type Mode = "fit" | "tiled" | "poster";

  // nastavení si okno pamatuje mezi otevřeními
  const saved = JSON.parse(localStorage.getItem("print") ?? "{}");
  let mode = $state<Mode>(saved.mode ?? "fit");
  let paper = $state<Paper>(saved.paper ?? "A4");
  let orientation = $state<Orientation>(saved.orientation ?? "auto");
  let scalePct = $state<number>(saved.scalePct ?? 60);
  let margin = $state<number>(saved.margin ?? 10);
  let portraits = $state<boolean>(saved.portraits ?? true);
  // nadpis se předvyplní jen při otevření okna
  // svelte-ignore state_referenced_locally
  let title = $state(defaultTitle);
  let busy = $state(false);
  let error = $state("");

  $effect(() => {
    localStorage.setItem("print", JSON.stringify({ mode, paper, orientation, scalePct, margin, portraits }));
  });

  const PAPER_MM: Record<Paper, [number, number]> = {
    A4: [210, 297],
    A3: [297, 420],
    A5: [148, 210],
    Letter: [215.9, 279.4],
  };
  const PT_PER_MM = 72 / 25.4;
  const PT_PER_PX = 0.75;

  /** Odhad počtu stránek; počítá stejně jako jádro. */
  const pages = $derived.by(() => {
    if (mode !== "tiled") return null;
    const scale = Math.max(5, scalePct) / 100;
    const titleH = title.trim() ? 40 : 0;
    const w = (layout.width + 48) * PT_PER_PX * scale;
    const h = (layout.height + 48 + titleH) * PT_PER_PX * scale;
    let [pw, ph] = PAPER_MM[paper].map((v) => v * PT_PER_MM);
    const landscape = orientation === "auto" ? w > h : orientation === "landscape";
    if (landscape) [pw, ph] = [ph, pw];
    const aw = pw - 2 * margin * PT_PER_MM;
    const ah = ph - 2 * margin * PT_PER_MM - 14;
    const n = (c: number, a: number) => Math.max(1, Math.ceil((c - 0.5) / a));
    return [n(w, aw), n(h, ah)];
  });

  const posterSize = $derived.by(() => {
    if (mode !== "poster") return null;
    const scale = Math.max(5, scalePct) / 100;
    const mm = (px: number) => Math.round((px * PT_PER_PX * scale) / PT_PER_MM + 2 * margin);
    return [mm(layout.width + 48), mm(layout.height + 48 + (title.trim() ? 40 : 0))];
  });

  function options() {
    const scale = Math.max(5, scalePct) / 100;
    return {
      paper,
      orientation,
      layout: mode === "fit" ? "fit" : mode === "tiled" ? { tiled: { scale } } : { poster: { scale } },
      margin_mm: margin,
      title: title.trim(),
    };
  }

  function svg(forFile = false) {
    // do souboru SVG portréty nejdou (jsou uložené v rodokmenu)
    return treeSvg(layout, { title: title.trim(), portraits: portraits && !forFile });
  }

  async function run(action: () => Promise<void>) {
    busy = true;
    error = "";
    try {
      await action();
    } catch (e) {
      error = typeof e === "object" && e && "message" in e ? String((e as { message: string }).message) : String(e);
    } finally {
      busy = false;
    }
  }

  function safeName() {
    return (title.trim() || "Strom").replace(/[\\/:*?"<>|]/g, "_");
  }

  const print = () =>
    run(async () => {
      await invoke("print_svg", { svg: svg(), options: options() });
    });

  const exportAs = (format: "pdf" | "png" | "svg") =>
    run(async () => {
      const names = { pdf: "Dokument PDF", png: "Obrázek PNG", svg: "Vektorový obrázek SVG" };
      const path = await save({
        defaultPath: `${safeName()}.${format}`,
        filters: [{ name: names[format], extensions: [format] }],
      });
      if (!path) return;
      await invoke("export_svg", {
        svg: svg(format === "svg"),
        format,
        options: options(),
        pngScale: 2,
        path,
      });
      onclose();
    });
</script>

<Modal title="Tisk a export stromu" {onclose}>
  <div class="form">
    <label class="row">Nadpis <input bind:value={title} placeholder="bez nadpisu" /></label>

    <fieldset>
      <legend>Rozložení</legend>
      <label><input type="radio" bind:group={mode} value="fit" /> Na jednu stránku</label>
      <label><input type="radio" bind:group={mode} value="tiled" /> Na více stránek k slepení</label>
      <label><input type="radio" bind:group={mode} value="poster" /> Plakát (jedna velká stránka pro tiskárnu)</label>
    </fieldset>

    <div class="grid">
      {#if mode !== "poster"}
        <label>Papír
          <select bind:value={paper}>
            <option value="A4">A4</option>
            <option value="A3">A3</option>
            <option value="A5">A5</option>
            <option value="Letter">Letter</option>
          </select>
        </label>
        <label>Orientace
          <select bind:value={orientation}>
            <option value="auto">podle stromu</option>
            <option value="portrait">na výšku</option>
            <option value="landscape">na šířku</option>
          </select>
        </label>
      {/if}
      {#if mode !== "fit"}
        <label>Velikost <span class="num"><input type="number" min="5" max="400" step="5" bind:value={scalePct} /> %</span></label>
      {/if}
      <label>Okraj <span class="num"><input type="number" min="0" max="50" bind:value={margin} /> mm</span></label>
    </div>

    <label class="check"><input type="checkbox" bind:checked={portraits} /> Portréty v boxech</label>

    {#if pages}
      <p class="note">Vyjde {pages[0] * pages[1]} {pages[0] * pages[1] === 1 ? "stránka" : pages[0] * pages[1] < 5 ? "stránky" : "stránek"} ({pages[0]} × {pages[1]}). Velikost 100 % odpovídá stromu na obrazovce.</p>
    {:else if posterSize}
      <p class="note">Plakát bude velký {posterSize[0]} × {posterSize[1]} mm.</p>
    {/if}
    {#if error}<p class="error">{error}</p>{/if}
  </div>

  {#snippet footer()}
    <button onclick={() => exportAs("png")} disabled={busy}>Obrázek PNG…</button>
    <button onclick={() => exportAs("svg")} disabled={busy}>SVG…</button>
    <button onclick={() => exportAs("pdf")} disabled={busy}>Uložit PDF…</button>
    <button class="primary" onclick={print} disabled={busy}>{busy ? "Připravuji…" : "Tisknout…"}</button>
  {/snippet}
</Modal>

<style>
  .form { display: flex; flex-direction: column; gap: 0.8rem; }
  label { display: flex; flex-direction: column; gap: 0.25rem; font-size: 0.85rem; color: var(--muted); }
  label.row input { font-size: 1rem; }
  fieldset { border: 1px solid var(--border); border-radius: 0.5rem; padding: 0.5rem 0.75rem; display: flex; flex-direction: column; gap: 0.35rem; }
  legend { font-size: 0.85rem; color: var(--muted); padding: 0 0.3rem; }
  fieldset label, label.check { flex-direction: row; align-items: center; gap: 0.5rem; color: inherit; font-size: 0.95rem; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(9rem, 1fr)); gap: 0.6rem; }
  .num { display: inline-flex; align-items: center; gap: 0.3rem; color: inherit; }
  .num input { width: 4.5rem; }
  .note { margin: 0; font-size: 0.85rem; color: var(--muted); }
  .error { margin: 0; color: #c0392b; }
</style>
