<script lang="ts">
  // Zaškrtávání skupin ve formuláři osoby. Nová osoba se rovnou nabídne do skupiny,
  // kterou má seznam osob ve filtru (v Ancestry 1 dotaz „přidat do aktivní skupiny?“).
  import { invoke } from "@tauri-apps/api/core";
  import type { GroupInfo } from "../search/api";
  import { activeGroup } from "./state.svelte";

  let { groups = $bindable() }: { groups?: number[] | null } = $props();
  let all = $state<GroupInfo[]>([]);
  let suggested = $state<string | null>(null);

  invoke<GroupInfo[]>("list_groups")
    .then((g) => {
      all = g;
      if (groups == null) {
        // nová osoba
        const active = activeGroup();
        const group = g.find((x) => x.id === active);
        groups = group ? [group.id] : [];
        suggested = group?.name ?? null;
      }
    })
    .catch(() => (all = []));

  function toggle(id: number, on: boolean) {
    const current = groups ?? [];
    groups = on ? [...current.filter((g) => g !== id), id] : current.filter((g) => g !== id);
  }
</script>

{#if all.length}
  <section class="groups">
    <h3>Skupiny</h3>
    <div class="list">
      {#each all as g (g.id)}
        <label><input type="checkbox" checked={groups?.includes(g.id) ?? false} onchange={(e) => toggle(g.id, e.currentTarget.checked)} /> {g.name}</label>
      {/each}
    </div>
    {#if suggested && groups?.length}
      <p class="hint">Osoba se přidá do skupiny „{suggested}“, kterou máte vybranou v seznamu osob. Pokud nemá, zrušte zaškrtnutí.</p>
    {/if}
  </section>
{/if}

<style>
  h3 { margin: 0 0 0.4rem; font-size: 0.9rem; }
  .list { display: flex; flex-wrap: wrap; gap: 0.3rem 1rem; }
  label { font-size: 0.9rem; }
  .hint { margin: 0.4rem 0 0; font-size: 0.8rem; color: var(--muted); }
</style>
