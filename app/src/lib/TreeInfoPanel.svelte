<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { Edited, UiError } from "$lib/types";

  /** Údaje o rodokmenu: název, autor, vytvořeno, spolupracovali, další údaje. */
  type TreeInfo = { name: string; author: string; created: string; coworkers: string; note: string };

  let {
    version,
    onedited,
    onname,
    onerror,
  }: {
    /** Mění se po každé úpravě (i po Zpět), aby se údaje načetly znovu. */
    version: number;
    onedited: (edited: Edited<unknown>) => void;
    onname: (name: string) => void;
    onerror: (message: string) => void;
  } = $props();

  const FIELDS: { key: keyof TreeInfo; label: string; multiline?: boolean; placeholder?: string }[] = [
    { key: "name", label: "Název", placeholder: "např. Rodokmen rodu Novákových" },
    { key: "author", label: "Autor" },
    { key: "created", label: "Vytvořeno", placeholder: "např. 1998 nebo jaro 2004" },
    { key: "coworkers", label: "Spolupracovali", multiline: true },
    { key: "note", label: "Další údaje", multiline: true },
  ];

  let info = $state<TreeInfo | null>(null);
  let draft = $state<TreeInfo | null>(null);
  let saving = $state(false);

  $effect(() => {
    version;
    invoke<TreeInfo>("tree_info")
      .then((i) => {
        info = i;
        if (i.name) onname(i.name);
      })
      .catch((e) => onerror((e as UiError).message ?? String(e)));
  });

  async function save() {
    if (!draft) return;
    saving = true;
    try {
      const edited = await invoke<Edited<null>>("set_tree_info", { info: draft });
      if (draft.name.trim()) onname(draft.name.trim());
      draft = null;
      onedited(edited as Edited<unknown>);
    } catch (e) {
      onerror((e as UiError).message ?? String(e));
    } finally {
      saving = false;
    }
  }

  function keydown(e: KeyboardEvent) {
    if (e.key === "Escape") draft = null;
    if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) save();
  }
</script>

<div class="tree-info">
  <h2>
    Údaje o rodokmenu
    {#if info && !draft}<button class="link" onclick={() => (draft = { ...info! })}>Upravit</button>{/if}
  </h2>
  {#if draft}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <form
      onsubmit={(e) => {
        e.preventDefault();
        save();
      }}
      onkeydown={keydown}
    >
      {#each FIELDS as f}
        <label>
          <span>{f.label}</span>
          {#if f.multiline}
            <textarea rows="3" bind:value={draft[f.key]} placeholder={f.placeholder ?? ""}></textarea>
          {:else}
            <input bind:value={draft[f.key]} placeholder={f.placeholder ?? ""} />
          {/if}
        </label>
      {/each}
      <div class="buttons">
        <button type="button" onclick={() => (draft = null)}>Zrušit</button>
        <button type="submit" class="primary" disabled={saving}>Uložit</button>
      </div>
    </form>
  {:else if info}
    {@const filled = FIELDS.filter((f) => info![f.key].trim())}
    {#if filled.length}
      <table>
        <tbody>
          {#each filled as f}
            <tr><td>{f.label}</td><td class="value">{info[f.key]}</td></tr>
          {/each}
        </tbody>
      </table>
    {:else}
      <p class="small muted">Zatím nevyplněno. Můžete doplnit název, autora a další údaje.</p>
    {/if}
  {/if}
</div>

<style>
  h2 {
    display: flex;
    align-items: baseline;
    gap: 0.75rem;
  }
  .link {
    font-size: 0.8rem;
    font-weight: normal;
  }
  form {
    display: grid;
    gap: 0.5rem;
    max-width: 36rem;
  }
  label {
    display: grid;
    grid-template-columns: 8rem 1fr;
    gap: 0.5rem;
    align-items: start;
  }
  label span {
    padding-top: 0.3rem;
  }
  textarea {
    resize: vertical;
    font: inherit;
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 0.5rem;
  }
  .value {
    white-space: pre-wrap;
  }
  .small {
    font-size: 0.85rem;
  }
  .muted {
    opacity: 0.7;
  }
  table td:first-child {
    padding-right: 1rem;
    opacity: 0.7;
    vertical-align: top;
  }
</style>
