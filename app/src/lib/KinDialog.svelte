<script lang="ts">
  // Příbuzní osoby (bratři, tety, bratranci, švagři…) a vztah k jiné osobě
  // s pojmenováním a cestou přes rodokmen.
  import { invoke } from "@tauri-apps/api/core";
  import Modal from "./Modal.svelte";
  import PersonChip from "./PersonChip.svelte";
  import PersonPicker from "./PersonPicker.svelte";
  import { BOX_H, BOX_W } from "./treeLayout";
  import { emptyView, GAP_X, GAP_Y, newKey, type ViewData } from "./viewLayout";
  import type { PersonRef, PersonSummary, UiError } from "./types";

  interface PathStep {
    person: PersonRef;
    link: string;
  }
  interface Relationship {
    name: string;
    blood: boolean;
    path: PathStep[];
    common_ancestors: PersonRef[];
  }

  let {
    person,
    people,
    tab = $bindable("kin"),
    onselect,
    onsaveview,
    onclose,
  }: {
    person: PersonRef;
    people: PersonSummary[];
    tab?: "kin" | "relation";
    onselect: (id: number) => void;
    onsaveview?: (data: ViewData, name: string) => void;
    onclose: () => void;
  } = $props();

  const KINDS: { group: string; items: [string, string][] }[] = [
    { group: "Nejbližší", items: [["parents", "Rodiče"], ["partners", "Partneři"], ["siblings", "Sourozenci"], ["brothers", "Bratři"], ["sisters", "Sestry"], ["children", "Děti"], ["sons", "Synové"], ["daughters", "Dcery"]] },
    { group: "Prarodiče a vnoučata", items: [["grandparents", "Dědové a babičky"], ["grandfathers", "Dědové"], ["grandmothers", "Babičky"], ["grandchildren", "Vnukové a vnučky"], ["grandsons", "Vnukové"], ["granddaughters", "Vnučky"]] },
    { group: "Širší rodina", items: [["uncles_and_aunts", "Strýcové a tety"], ["uncles", "Strýcové"], ["aunts", "Tety"], ["cousins", "Bratranci a sestřenice"], ["male_cousins", "Bratranci"], ["female_cousins", "Sestřenice"], ["nephews_and_nieces", "Synovci a neteře"], ["nephews", "Synovci"], ["nieces", "Neteře"]] },
    { group: "Přes sňatek", items: [["parents_in_law", "Tchán a tchyně"], ["sons_in_law", "Zeťové"], ["daughters_in_law", "Snachy"], ["brothers_in_law", "Švagři"], ["sisters_in_law", "Švagrové"]] },
    { group: "Celé linie", items: [["ancestors", "Všichni předci"], ["descendants", "Všichni potomci"]] },
  ];
  const remembered = localStorage.getItem("kin") ?? "cousins";
  let kind = $state(remembered);
  let list = $state<PersonRef[] | null>(null);
  let error = $state("");

  $effect(() => {
    localStorage.setItem("kin", kind);
    const k = kind;
    list = null;
    invoke<PersonRef[]>("kin", { person: person.id, kind: k })
      .then((l) => {
        if (k === kind) list = l;
      })
      .catch((e) => (error = (e as UiError).message ?? String(e)));
  });

  // vztah k jiné osobě
  let other = $state<number | null>(null);
  let there = $state<Relationship | null | undefined>(undefined);
  let back = $state<Relationship | null>(null);
  $effect(() => {
    const o = other;
    there = undefined;
    back = null;
    if (o === null) return;
    Promise.all([
      invoke<Relationship | null>("relationship", { from: person.id, to: o }),
      invoke<Relationship | null>("relationship", { from: o, to: person.id }),
    ])
      .then(([a, b]) => {
        if (o !== other) return;
        there = a;
        back = b;
      })
      .catch((e) => (error = (e as UiError).message ?? String(e)));
  });

  const otherRef = $derived(there?.path.at(-1)?.person ?? null);

  function go(id: number) {
    onselect(id);
    onclose();
  }

  /** Cesta jako uložené zobrazení: generace pod sebou, partneři vedle sebe. */
  function saveView() {
    if (!there || !onsaveview || !otherRef) return;
    const data = emptyView();
    let level = 0;
    let x = 0;
    there.path.forEach((s, i) => {
      if (i > 0) {
        if (s.link.match(/^(otec|matka|rodič)$/)) level--;
        else if (s.link.match(/^(syn|dcera|dítě)$/)) level++;
        x += /^(otec|matka|rodič|syn|dcera|dítě)$/.test(s.link) ? (BOX_W + GAP_X) / 2 : BOX_W + GAP_X;
      }
      data.boxes.push({ key: newKey("b"), person: s.person.id, x: Math.round(x), y: level * (BOX_H + GAP_Y) });
    });
    const minY = Math.min(...data.boxes.map((b) => b.y));
    for (const b of data.boxes) b.y -= minY;
    data.comments.push({
      key: newKey("c"),
      text: `${otherRef.name}: ${there.name} (z pohledu osoby ${person.name})`,
      x: 0,
      y: Math.max(...data.boxes.map((b) => b.y)) + BOX_H + 40,
    });
    onsaveview(data, `Vztah: ${person.name} a ${otherRef.name}`);
    onclose();
  }
</script>

<Modal title="Příbuzní a vztahy: {person.name}" {onclose} wide>
  <div class="tabs">
    <button class:on={tab === "kin"} onclick={() => (tab = "kin")}>Příbuzní</button>
    <button class:on={tab === "relation"} onclick={() => (tab = "relation")}>Vztah k jiné osobě</button>
  </div>
  {#if error}<p class="error-text">{error}</p>{/if}

  {#if tab === "kin"}
    <div class="kin">
      <select bind:value={kind} size="14" aria-label="Druh příbuzných">
        {#each KINDS as g (g.group)}
          <optgroup label={g.group}>
            {#each g.items as [value, label] (value)}<option {value}>{label}</option>{/each}
          </optgroup>
        {/each}
      </select>
      <div class="result">
        {#if list === null}
          <p class="muted">Hledám…</p>
        {:else if list.length === 0}
          <p class="muted">V rodokmenu nikoho takového nemá.</p>
        {:else}
          <p class="muted small">Nalezeno: {list.length}. Kliknutím přejdete na kartu.</p>
          <div class="chips">
            {#each list as p (p.id)}<PersonChip person={p} onselect={go} />{/each}
          </div>
        {/if}
      </div>
    </div>
  {:else}
    <div class="relation">
      <div class="pick">
        <PersonPicker {people} exclude={[person.id]} bind:selected={other} />
      </div>
      <div class="answer">
        {#if other === null}
          <p class="muted">Vyberte osobu a program pojmenuje vztah a ukáže, přes koho vede.</p>
        {:else if there === undefined}
          <p class="muted">Hledám…</p>
        {:else if there === null || !otherRef}
          <p>Tyto osoby spolu v rodokmenu nijak spojené nejsou.</p>
        {:else}
          <p class="big">{otherRef.name} je <strong>{there.name}</strong></p>
          <p class="muted small">z pohledu osoby {person.name}</p>
          {#if back}
            <p>{person.name} je <strong>{back.name}</strong> <span class="muted small">z pohledu osoby {otherRef.name}</span></p>
          {/if}
          {#if there.common_ancestors.length}
            <p class="small muted">Nejbližší společní předci:</p>
            <div class="chips">{#each there.common_ancestors as a (a.id)}<PersonChip person={a} onselect={go} />{/each}</div>
          {/if}
          <p class="small muted">Cesta přes rodokmen:</p>
          <ol class="path">
            {#each there.path as s, i (i)}
              <li>
                {#if s.link}<span class="link-word">{s.link}</span>{/if}
                <PersonChip person={s.person} onselect={go} />
              </li>
            {/each}
          </ol>
        {/if}
      </div>
    </div>
  {/if}

  {#snippet footer()}
    {#if tab === "relation" && there && onsaveview}
      <button onclick={saveView} title="Uloží cestu mezi osobami jako zobrazení k úpravám a tisku">Uložit jako zobrazení</button>
    {/if}
    <button onclick={onclose}>Zavřít</button>
  {/snippet}
</Modal>

<style>
  .tabs { display: flex; gap: 0.25rem; margin-bottom: 0.75rem; border-bottom: 1px solid var(--border); }
  .tabs button { border-bottom: none; border-radius: 0.4rem 0.4rem 0 0; background: transparent; margin-bottom: -1px; }
  .tabs button.on { background: var(--bg, #f6f7f9); border-color: var(--border); font-weight: 600; }
  .kin, .relation { display: grid; grid-template-columns: 15rem 1fr; gap: 1rem; min-height: 22rem; }
  .kin select { width: 100%; height: 22rem; }
  .chips { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .error-text { color: #c0392b; }
  .big { font-size: 1.1rem; margin-bottom: 0; }
  .path { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.3rem; }
  .path li { display: flex; align-items: center; gap: 0.5rem; }
  .link-word { min-width: 5.5rem; text-align: right; font-size: 0.85rem; color: var(--muted); }
  .link-word::after { content: " ↓"; }
  .answer { min-width: 0; }
</style>
