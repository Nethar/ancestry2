<script lang="ts">
  // Nastavení programu. Zatím vlastní texty na klávesách F9–F12.
  import Modal from "./Modal.svelte";
  import { SNIPPET_KEYS, loadSnippets, saveSnippets } from "./snippets";

  let { onclose }: { onclose: () => void } = $props();
  let snippets = $state(loadSnippets());

  function done() {
    saveSnippets($state.snapshot(snippets));
    onclose();
  }
</script>

<Modal title="Nastavení" {onclose}>
  <h3>Vlastní texty na klávesách</h3>
  <p class="muted small">Stiskem klávesy se text vloží do pole, ve kterém právě píšete. Hodí se pro často opakované údaje, třeba název farnosti nebo matriky.</p>
  <div class="grid">
    {#each SNIPPET_KEYS as key, i (key)}
      <label for="snippet-{key}"><kbd>{key}</kbd></label>
      <input id="snippet-{key}" bind:value={snippets[i]} placeholder="nevyplněno" />
    {/each}
  </div>
  {#snippet footer()}
    <button onclick={onclose}>Zrušit</button>
    <button class="primary" onclick={done}>Uložit</button>
  {/snippet}
</Modal>

<style>
  h3 { margin: 0 0 0.3rem; font-size: 1rem; }
  .grid { display: grid; grid-template-columns: auto 1fr; gap: 0.4rem 0.6rem; align-items: center; margin-top: 0.6rem; }
  kbd { font-family: inherit; border: 1px solid var(--border); border-radius: 0.3rem; padding: 0.05rem 0.35rem; font-size: 0.85rem; }
</style>
