<script lang="ts">
  // Vzhled boxů: které údaje box ukazuje (šablona řádků s údaji ve složených
  // závorkách), šířka boxu, portrét barevně / černobíle / bez a popisek svatby.
  import Modal from "./Modal.svelte";
  import TreeBox from "./TreeBox.svelte";
  import {
    boxSize,
    DEFAULT_BOX,
    fillLine,
    normalizeStyle,
    PERSON_TOKENS,
    personLines,
    PRESETS,
    UNION_TOKENS,
    type BoxStyle,
  } from "./boxStyle";
  import type { NodeBox } from "./treeLayout";

  let {
    style,
    title = "Vzhled boxů",
    onapply,
    onclose,
  }: { style: BoxStyle; title?: string; onapply: (s: BoxStyle) => void; onclose: () => void } = $props();

  // svelte-ignore state_referenced_locally
  let draft = $state<BoxStyle>(normalizeStyle(structuredClone($state.snapshot(style))));
  /** Pole, do kterého se vkládá údaj kliknutím (osoba: číslo řádku, svatba: "w0"/"w1"). */
  let focused = $state<number | string>(0);
  const inputs: Record<string, HTMLInputElement | null> = $state({});

  function insert(token: string) {
    const key = String(focused);
    const el = inputs[key];
    const text = `{${token}}`;
    const apply = (old: string) => {
      const at = el?.selectionStart ?? old.length;
      const end = el?.selectionEnd ?? at;
      const pre = old.slice(0, at);
      const sep = pre && !/\s$/.test(pre) ? " " : "";
      return { value: pre + sep + text + old.slice(end), caret: (pre + sep + text).length };
    };
    if (typeof focused === "number") {
      const line = draft.lines[focused];
      if (!line) return;
      const r = apply(line.text);
      line.text = r.value;
      queueMicrotask(() => el?.setSelectionRange(r.caret, r.caret));
    } else {
      const i = Number(focused.slice(1));
      while (draft.wedding.length <= i) draft.wedding.push("");
      const r = apply(draft.wedding[i]);
      draft.wedding[i] = r.value;
    }
    el?.focus();
  }

  function addLine() {
    draft.lines.push({ text: "", bold: false });
    focused = draft.lines.length - 1;
  }

  function preset(p: Partial<BoxStyle>) {
    draft = normalizeStyle({ ...$state.snapshot(draft), wide: false, ...structuredClone(p) });
  }

  const weddingOn = $derived(draft.wedding.some((l) => l.trim()));
  function setWedding(on: boolean) {
    draft.wedding = on ? ["⚭ {svatba}", "{místo svatby}"] : [];
  }

  // náhled se smyšlenou osobou
  const sample: Record<string, string> = {
    given: "Jan",
    surname: "Novák",
    birth_surname: "Novák",
    title_before: "Ing.",
    birth: "12.3.1901",
    birth_place: "Brno",
    baptism: "14.3.1901",
    death: "5.11.1975",
    death_place: "Praha",
    death_cause: "",
    burial_place: "Praha-Olšany",
    age: "74",
    occupation: "kovář",
    occupation_all: "kovář, sedlář",
    education: "měšťanská škola",
    residence: "Brno",
    ident: "42",
  };
  const preview = $derived.by(() => {
    const person = { id: 0, name: "Jan Novák", sex: "Male" as const, living: false, birth: "12.3.1901", death: "5.11.1975", portrait: null };
    const size = boxSize(draft);
    const node: NodeBox = {
      key: "preview",
      person,
      x: 0,
      y: 0,
      root: false,
      hasParents: false,
      hasChildren: false,
      parentsShown: false,
      childrenShown: false,
      lines: personLines(person, sample, draft),
    };
    const wedding = draft.wedding
      .filter((l) => l.trim())
      .map((l) => fillLine(l, (t) => ({ svatba: "1.5.1925", "místo svatby": "Olomouc" })[t] ?? ""));
    return { node, ...size, wedding };
  });
</script>

<Modal {title} {onclose} wide>
  <div class="cols">
    <div class="form">
      <div class="presets">
        <span class="muted">Hotové šablony:</span>
        {#each PRESETS as p (p.label)}<button class="small" onclick={() => preset(p.style)}>{p.label}</button>{/each}
      </div>

      <fieldset>
        <legend>Řádky boxu osoby</legend>
        {#each draft.lines as line, i (i)}
          <div class="line">
            <input
              bind:this={inputs[String(i)]}
              bind:value={line.text}
              onfocus={() => (focused = i)}
              class:active={focused === i}
              placeholder="např. * {'{narození}'} {'{místo narození}'}"
              aria-label="Řádek {i + 1}"
            />
            <label class="check" title="Tučně a větším písmem"><input type="checkbox" bind:checked={line.bold} /> tučně</label>
            <button class="icon" onclick={() => draft.lines.splice(i, 1)} disabled={draft.lines.length < 2} title="Odebrat řádek" aria-label="Odebrat řádek">✕</button>
          </div>
        {/each}
        <button class="small" onclick={addLine} disabled={draft.lines.length >= 8}>+ Řádek</button>
        <p class="muted small">Kliknutím vložíte údaj do vybraného řádku. Řádek, ve kterém není žádný údaj vyplněný, zůstane prázdný.</p>
        <div class="tokens">
          {#each PERSON_TOKENS as t (t.key)}
            <button class="chip" onclick={() => insert(t.token)} disabled={typeof focused !== "number"}>{t.token}</button>
          {/each}
        </div>
      </fieldset>

      <div class="row">
        <label class="check"><input type="checkbox" bind:checked={draft.wide} /> Široké boxy</label>
        <span class="muted">Portrét:</span>
        <label class="check"><input type="radio" bind:group={draft.photo} value="color" /> barevně</label>
        <label class="check"><input type="radio" bind:group={draft.photo} value="gray" /> černobíle</label>
        <label class="check"><input type="radio" bind:group={draft.photo} value="none" /> bez</label>
      </div>

      <fieldset>
        <legend><label class="check"><input type="checkbox" checked={weddingOn} onchange={(e) => setWedding((e.currentTarget as HTMLInputElement).checked)} /> Popisek svatby u partnerů</label></legend>
        {#if weddingOn}
          {#each [0, 1] as i (i)}
            <input
              bind:this={inputs[`w${i}`]}
              value={draft.wedding[i] ?? ""}
              oninput={(e) => {
                while (draft.wedding.length <= i) draft.wedding.push("");
                draft.wedding[i] = (e.currentTarget as HTMLInputElement).value;
              }}
              onfocus={() => (focused = `w${i}`)}
              class:active={focused === `w${i}`}
              aria-label="Popisek svatby, řádek {i + 1}"
            />
          {/each}
          <div class="tokens">
            {#each UNION_TOKENS as t (t.key)}
              <button class="chip" onclick={() => insert(t.token)} disabled={typeof focused === "number"}>{t.token}</button>
            {/each}
          </div>
        {/if}
      </fieldset>
    </div>

    <div class="preview">
      <span class="muted small">Náhled</span>
      <svg width={preview.boxW + 2} height={preview.boxH + 2 + (preview.wedding.length ? 44 : 0)}>
        <g class="node Male" transform="translate(1 1)">
          <TreeBox node={preview.node} w={preview.boxW} h={preview.boxH} photo={draft.photo} clipId="preview-clip" />
        </g>
        {#each preview.wedding as l, i}
          <text class="wlabel" x={preview.boxW / 2} y={preview.boxH + 18 + i * 14}>{l}</text>
        {/each}
      </svg>
    </div>
  </div>

  {#snippet footer()}
    <button onclick={() => (draft = normalizeStyle(structuredClone(DEFAULT_BOX)))}>Výchozí</button>
    <span class="spacer"></span>
    <button onclick={onclose}>Zrušit</button>
    <button class="primary" onclick={() => onapply(normalizeStyle($state.snapshot(draft)))}>Použít</button>
  {/snippet}
</Modal>

<style>
  .cols { display: grid; grid-template-columns: 1fr auto; gap: 1rem; align-items: start; }
  .form { display: flex; flex-direction: column; gap: 0.75rem; min-width: 0; }
  fieldset { border: 1px solid var(--border); border-radius: 0.5rem; padding: 0.5rem 0.75rem; display: flex; flex-direction: column; gap: 0.4rem; }
  legend { font-size: 0.85rem; color: var(--muted); padding: 0 0.3rem; }
  .line { display: flex; gap: 0.4rem; align-items: center; }
  .line input:not([type]) { flex: 1; min-width: 0; }
  input.active { border-color: var(--accent); }
  .check { display: inline-flex; align-items: center; gap: 0.3rem; font-size: 0.9rem; white-space: nowrap; }
  .row { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; }
  .presets { display: flex; gap: 0.4rem; align-items: center; flex-wrap: wrap; }
  .tokens { display: flex; flex-wrap: wrap; gap: 0.3rem; }
  .chip { font-size: 0.8rem; padding: 0.1rem 0.5rem; border-radius: 1rem; }
  .small { font-size: 0.85rem; }
  p.small { margin: 0; }
  .muted { color: var(--muted); }
  .icon { padding: 0.1rem 0.45rem; }
  .spacer { flex: 1; }
  .preview { display: flex; flex-direction: column; gap: 0.3rem; position: sticky; top: 0; }
  .preview svg { overflow: visible; }
  .wlabel { font-size: 10.5px; fill: var(--muted); text-anchor: middle; }
</style>
