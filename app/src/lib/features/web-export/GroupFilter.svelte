<script lang="ts">
  // Výběr osob podle skupin: jen vybrané skupiny, nebo všechny kromě skrytých.
  // Společné pro export webu a tabulky.
  import { invoke } from "@tauri-apps/api/core";
  import type { Selection } from "./types";

  let { selection = $bindable() }: { selection: Selection } = $props();
  let groups = $state<string[]>([]);
  invoke<string[]>("export_groups").then((g) => {
    groups = g;
    // skupiny, které v rodokmenu už nejsou, z uloženého výběru vypustí
    selection.groups_only = selection.groups_only.filter((x) => g.includes(x));
    selection.groups_hide = selection.groups_hide.filter((x) => g.includes(x));
  }).catch(() => null);

  function toggle(list: "groups_only" | "groups_hide", name: string, on: boolean) {
    const other = list === "groups_only" ? "groups_hide" : "groups_only";
    selection[list] = on ? [...selection[list], name] : selection[list].filter((x) => x !== name);
    if (on) selection[other] = selection[other].filter((x) => x !== name);
  }
</script>

{#if groups.length}
  <fieldset class="groups">
    <legend>Osoby podle skupin</legend>
    <table>
      <thead><tr><th></th><th>jen tyto</th><th>vynechat</th></tr></thead>
      <tbody>
        {#each groups as g (g)}
          <tr>
            <td>{g}</td>
            <td><input type="checkbox" aria-label={`Jen skupina ${g}`} checked={selection.groups_only.includes(g)}
              onchange={(e) => toggle("groups_only", g, e.currentTarget.checked)} /></td>
            <td><input type="checkbox" aria-label={`Vynechat skupinu ${g}`} checked={selection.groups_hide.includes(g)}
              onchange={(e) => toggle("groups_hide", g, e.currentTarget.checked)} /></td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="hint">Bez zaškrtnutí ve sloupci „jen tyto“ se exportují všechny osoby.</p>
  </fieldset>
{/if}

<style>
  fieldset { border: 1px solid var(--border); border-radius: 0.5rem; padding: 0.4rem 0.75rem; }
  legend { font-size: 0.85rem; color: var(--muted); padding: 0 0.3rem; }
  table { border-collapse: collapse; font-size: 0.9rem; }
  th { font-weight: normal; font-size: 0.8rem; color: var(--muted); padding: 0 0.6rem; }
  td { padding: 0.1rem 0.6rem 0.1rem 0; }
  td:not(:first-child) { text-align: center; }
  .hint { margin: 0.3rem 0 0; font-size: 0.8rem; color: var(--muted); }
</style>
