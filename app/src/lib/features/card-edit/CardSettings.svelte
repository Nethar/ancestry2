<script lang="ts">
  // Oddíl okna Nastavení: úpravy přímo na kartě osoby.
  import { untrack } from "svelte";
  import type { SettingsProps } from "../types";
  import { inlineCardEditing, setInlineCardEditing } from "./prefs.svelte";
  import { tx } from "./texts";

  let { onsave }: SettingsProps = $props();
  let inline = $state(inlineCardEditing());
  untrack(() => onsave)(() => setInlineCardEditing(inline));
</script>

<label class="check">
  <input id="card-edit-inline" type="checkbox" bind:checked={inline} />
  {tx().inline}
</label>
<p class="muted small">{tx().inlineHint}</p>

<style>
  .check { display: flex; gap: 0.4rem; align-items: center; margin: 0.25rem 0; }
</style>
