<script lang="ts">
  // Textové shrnutí osoby nebo svatby (jako v Ancestry 1): uložit, zkopírovat, vytisknout.
  import { invoke } from "@tauri-apps/api/core";
  import { save } from "@tauri-apps/plugin-dialog";
  import Modal from "./Modal.svelte";

  let {
    title,
    person,
    family = null,
    fileName,
    onclose,
    onerror,
  }: {
    title: string;
    person: number;
    family?: number | null;
    fileName: string;
    onclose: () => void;
    onerror: (message: string) => void;
  } = $props();

  let text = $state("");
  let copied = $state(false);

  $effect(() => {
    invoke<string | null>("summary_text", { person, family })
      .then((t) => (text = t ?? ""))
      .catch((e) => onerror(e.message ?? String(e)));
  });

  const safe = () => fileName.replace(/[\\/:*?"<>|]+/g, " ").trim() || "shrnutí";

  async function saveFile() {
    const path = await save({ defaultPath: `${safe()}.txt`, filters: [{ name: "Text", extensions: ["txt"] }] });
    if (!path) return;
    await invoke("save_text", { path, text }).catch((e) => onerror(e.message ?? String(e)));
  }

  async function copy() {
    await navigator.clipboard.writeText(text);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  function esc(s: string) {
    return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
  }

  /** Tisk přes PDF: text jako jedna stránka A4. */
  async function print() {
    const lines = text.split("\n");
    const lh = 15;
    const height = 40 + lines.length * lh;
    const body = lines
      .map((l, i) => {
        const indent = (l.match(/^ */)?.[0].length ?? 0) * 3;
        const bold = i === 0 ? ' font-weight="bold" font-size="15"' : "";
        return `<text x="${20 + indent}" y="${30 + i * lh}"${bold} xml:space="preserve">${esc(l.trim())}</text>`;
      })
      .join("");
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="555" height="${height}" font-family="Noto Sans" font-size="11" fill="#111">${body}</svg>`;
    await invoke("print_svg", {
      svg,
      options: { paper: "A4", orientation: "portrait", layout: "fit", margin_mm: 15, title: "" },
    }).catch((e) => onerror(e.message ?? String(e)));
  }
</script>

<Modal {title} {onclose} wide>
  <textarea readonly value={text} rows="22"></textarea>
  {#snippet footer()}
    <button onclick={copy}>{copied ? "Zkopírováno ✓" : "Kopírovat"}</button>
    <button onclick={saveFile}>Uložit…</button>
    <button onclick={print}>Tisknout…</button>
    <span style="flex: 1"></span>
    <button class="primary" onclick={onclose}>Zavřít</button>
  {/snippet}
</Modal>

<style>
  textarea {
    width: 100%;
    box-sizing: border-box;
    font-family: ui-monospace, "SF Mono", Menlo, Consolas, monospace;
    font-size: 0.85rem;
    line-height: 1.45;
    resize: vertical;
  }
</style>
