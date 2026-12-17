<script lang="ts">
  import { tx } from "./texts";
  import { t } from "$lib/i18n";
  // Vložení vybraných souborů: druh, název, rok a způsob uložení (do rodokmenu, nebo odkazem).
  import { untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import { extension, fileName, isImagePath, kindLabel, prefs, savePrefs, stem, type NewMedia } from "./api";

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

<Modal title={personName ? tx().insertToPerson(personName) : tx().insertToTree} {onclose} wide>
  <table>
    <thead><tr><th>{tx().file}</th><th>{tx().kind}</th><th>{tx().name}</th><th>{tx().year}</th></tr></thead>
    <tbody>
      {#each files as f, i (f.path)}
        <tr>
          <td class="file" title={f.path}>{fileName(f.path)}</td>
          <td>
            <select bind:value={f.kind} aria-label={tx().kind}>
              {#each ["photo", "document", "file"] as k}<option value={k}>{kindLabel(k)}</option>{/each}
            </select>
          </td>
          <td><input bind:value={f.title} aria-label={tx().name} /></td>
          <td><input class="year" bind:value={f.year} aria-label={tx().year} /></td>
          <td>
            {#if files.length > 1}
              <button class="icon" title={tx().dontInsert} onclick={() => files.splice(i, 1)}>✕</button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
  {#if files.some((f) => f.kind !== "file" && !isImagePath(f.path) && extension(f.path) !== "pdf")}
    <p class="muted small">{tx().notImages}</p>
  {/if}
  <fieldset>
    <label><input type="radio" bind:group={link} value={false} /> {tx().embedOption} <span class="muted">{tx().embedHint}</span></label>
    <label><input type="radio" bind:group={link} value={true} /> {tx().linkOption} <span class="muted">{tx().linkHint}</span></label>
  </fieldset>
  {#snippet footer()}
    <button onclick={onclose}>{t().common.cancel}</button>
    <button class="primary" onclick={insert} disabled={busy || !files.length}>
      {busy ? tx().inserting : files.length === 1 ? tx().insert : tx().insertN(files.length)}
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
