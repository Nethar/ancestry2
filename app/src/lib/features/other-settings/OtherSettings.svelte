<script lang="ts">
  // Oddíl okna Nastavení: jiná nastavení (řazení ID, způsob vkládání souborů).
  import { prefs, savePrefs } from "../media/api";
  import { untrack } from "svelte";
  import type { SettingsProps } from "../types";
  import { otherSettings, saveOtherSettings } from "./prefs.svelte";
  import { tx } from "./texts";

  let { onsave }: SettingsProps = $props();
  let idAlphabetical = $state(otherSettings().idAlphabetical);
  let link = $state(prefs().link ? "link" : "embed");

  untrack(() => onsave)(() => {
    saveOtherSettings({ idAlphabetical });
    savePrefs({ link: link === "link" });
  });
</script>

<label class="check">
  <input id="other-id-alphabetical" type="checkbox" bind:checked={idAlphabetical} />
  {tx().idAlphabetical}
</label>
<label class="row" for="other-media-link">
  {tx().mediaLink}
  <select id="other-media-link" bind:value={link}>
    <option value="embed">{tx().mediaEmbedOption}</option>
    <option value="link">{tx().mediaLinkOption}</option>
  </select>
</label>
<p class="muted small">{tx().mediaHint}</p>

<style>
  .check { display: flex; gap: 0.4rem; align-items: center; margin: 0.25rem 0; }
  .row { display: flex; gap: 0.6rem; align-items: center; margin: 0.5rem 0 0.2rem; flex-wrap: wrap; }
</style>
