<script lang="ts">
  // Vložení vybraných souborů: druh, název, rok a způsob uložení (do rodokmenu, nebo odkazem).
  import { untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import { extension, fileName, isImagePath, KIND_LABELS, prefs, savePrefs, stem, type NewMedia } from "./api";

  let {
    paths,
    personName = null,
    defaultKind = null,
    oninsert,
    onclose,
  }: {
    paths: string[];
    personName?: string | null;
    /** Druh, který se nabídne všem souborům (jinak podle přípony). */
    defaultKind?: string | null;
    oninsert: (files: NewMedia[]) => Promise<boolean>;
    onclose: () => void;
  } = $props();

  let link = $state(prefs().link);
  let busy = $state(false);
  let files = $state<NewMedia[]>(
    untrack(() => paths).map((path) => ({
      path,
      kind: untrack(() => defaultKind) ?? (isImagePath(path) ? "photo" : "file"),
      title: stem(path),
      year: /\b(1[5-9]\d\d|20\d\d)\b/.exec(stem(path))?.[1] ?? "",
      comment: "",
      link: false,
    })),
  );

  async function insert() {
    busy = true;
    savePrefs({ link });
    const ok = await oninsert(files.map((f) => ({ ...f, link })));
    busy = false;
    if (ok) onclose();
  }
</script>

<Modal title={personName ? `Vložit k osobě ${personName}` : "Vložit do rodokmenu"} {onclose} wide>
  <table>
    <thead><tr><th>Soubor</th><th>Druh</th><th>Název</th><th>Rok</th></tr></thead>
    <tbody>
      {#each files as f, i (f.path)}
        <tr>
          <td class="file" title={f.path}>{fileName(f.path)}</td>
          <td>
            <select bind:value={f.kind} aria-label="Druh">
              {#each ["photo", "document", "file"] as k}<option value={k}>{KIND_LABELS[k]}</option>{/each}
            </select>
          </td>
          <td><input bind:value={f.title} aria-label="Název" /></td>
          <td><input class="year" bind:value={f.year} aria-label="Rok" /></td>
          <td>
            {#if files.length > 1}
              <button class="icon" title="Nevkládat" onclick={() => files.splice(i, 1)}>✕</button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if files.some((f) => f.kind !== "file" && !isImagePath(f.path) && extension(f.path) !== "pdf")}
    <p class="muted small">Soubory, které nejsou obrázky, se zobrazí jako ikona a otevřou se v jiném programu.</p>
  {/if}
  <fieldset>
    <label><input type="radio" bind:group={link} value={false} /> Uložit do rodokmenu <span class="muted">(doporučeno: soubor se nikdy neztratí a přenese se s rodokmenem)</span></label>
    <label><input type="radio" bind:group={link} value={true} /> Jen odkaz na soubor na disku <span class="muted">(rodokmen zůstane menší, soubor ale nesmíte přesunout)</span></label>
  </fieldset>
  {#snippet footer()}
    <button onclick={onclose}>Zrušit</button>
    <button class="primary" onclick={insert} disabled={busy || !files.length}>
      {busy ? "Vkládám…" : files.length === 1 ? "Vložit" : `Vložit (${files.length})`}
    </button>
  {/snippet}
</Modal>

<style>
  table { width: 100%; border-collapse: collapse; }
  th { text-align: left; font-weight: 500; color: var(--muted); font-size: 0.8rem; padding: 0 0.3rem 0.3rem; }
  td { padding: 0.2rem 0.3rem; }
  td input { width: 100%; box-sizing: border-box; }
  .year { width: 5rem; }
  .file { max-width: 14rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  fieldset { border: none; padding: 0; margin: 1rem 0 0; display: flex; flex-direction: column; gap: 0.4rem; }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  .icon { border: none; background: transparent; color: var(--muted); }
</style>
