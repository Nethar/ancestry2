<script lang="ts">
  // Filtr seznamu osob v hlavním okně: všechny osoby, nepřipojené osoby nebo členové skupiny
  // (v Ancestry 1 výběr skupiny nad seznamem, „_VŠICHNI“).
  import { invoke } from "@tauri-apps/api/core";
  import type { GroupInfo } from "../search/api";
  import { listFilter } from "./state.svelte";

  let { version }: { version: number } = $props();
  let groups = $state<GroupInfo[]>([]);

  $effect(() => {
    void version;
    const value = listFilter.value;
    invoke<GroupInfo[]>("list_groups")
      .then(async (g) => {
        groups = g;
        if (value === null) listFilter.ids = null;
        else if (value === "unconnected") listFilter.ids = new Set(await invoke<number[]>("unconnected_persons"));
        else if (g.some((x) => x.id === value)) listFilter.ids = new Set(await invoke<number[]>("group_members", { id: value }));
        else {
          // skupina mezitím zanikla
          listFilter.value = null;
          listFilter.ids = null;
        }
      })
      .catch(() => (groups = []));
  });

  let selectValue = $derived(listFilter.value === null ? "" : String(listFilter.value));
</script>

<select
  class="filter"
  value={selectValue}
  title="Které osoby ukázat v seznamu"
  aria-label="Filtr seznamu"
  onchange={(e) => {
    const v = (e.currentTarget as HTMLSelectElement).value;
    listFilter.value = v === "" ? null : v === "unconnected" ? "unconnected" : Number(v);
  }}
>
  <option value="">všechny osoby</option>
  <option value="unconnected">nepřipojené osoby</option>
  {#if groups.length}
    <optgroup label="Skupiny">
      {#each groups as g (g.id)}<option value={String(g.id)}>{g.name} ({g.members})</option>{/each}
    </optgroup>
  {/if}
</select>

<style>
  .filter { font-size: 0.8rem; padding: 0.1rem 0.2rem; max-width: 9rem; }
</style>
