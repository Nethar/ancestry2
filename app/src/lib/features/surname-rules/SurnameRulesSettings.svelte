<script lang="ts">
  // Oddíl okna Nastavení: předvyplnění příjmení u nových příbuzných.
  import { untrack } from "svelte";
  import type { SettingsProps } from "../types";
  import { loadSurnameRules, saveSurnameRules, type SurnameRules } from "./rules";
  import { tx } from "./texts";

  let { onsave }: SettingsProps = $props();
  let rules = $state(loadSurnameRules());
  untrack(() => onsave)(() => saveSurnameRules($state.snapshot(rules)));

  const keys: (keyof SurnameRules)[] = ["parents", "children", "partner", "genderForms"];
</script>

<p class="muted small">{tx().hint}</p>
{#each keys as key (key)}
  <label class="check">
    <input id="surname-rule-{key}" type="checkbox" bind:checked={rules[key]} />
    {tx()[key]}
  </label>
{/each}

<style>
  .check { display: flex; gap: 0.4rem; align-items: center; margin: 0.25rem 0; }
</style>
