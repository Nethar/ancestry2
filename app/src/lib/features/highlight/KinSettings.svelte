<script lang="ts">
  // Nastavení zvýraznění příbuzných v seznamu osob (zapnutí a barvy).
  import { KIN_LABELS, kinHighlight, resetKinColors, saveKinHighlight, type KinKind } from "./kin.svelte";
</script>

<label><input type="checkbox" bind:checked={kinHighlight.on} onchange={saveKinHighlight} /> zvýraznit příbuzné vybrané osoby</label>
{#if kinHighlight.on}
  <div class="colors">
    {#each Object.entries(KIN_LABELS) as [kind, label] (kind)}
      <label title="Barva: {label}">
        <span class="swatch" style="background: {kinHighlight.colors[kind as KinKind]}"></span>
        <input type="color" bind:value={kinHighlight.colors[kind as KinKind]} onchange={saveKinHighlight} />
        {label}
      </label>
    {/each}
    <button class="link" onclick={resetKinColors}>výchozí barvy</button>
  </div>
{/if}

<style>
  .colors { display: flex; flex-wrap: wrap; gap: 0.2rem 0.7rem; align-items: center; padding-left: 1.3rem; }
  .colors label { display: inline-flex; align-items: center; gap: 0.25rem; }
  .colors label { position: relative; cursor: pointer; }
  .swatch { width: 0.9rem; height: 0.9rem; border-radius: 0.2rem; border: 1px solid var(--border); }
  /* systémový výběr barvy se otevře klikem na štítek, samotné pole je skryté */
  input[type="color"] { position: absolute; left: 0; top: 0; width: 1px; height: 1px; opacity: 0; padding: 0; border: 0; }
  .link { border: none; background: transparent; text-decoration: underline; color: inherit; padding: 0; font-size: inherit; }
</style>
