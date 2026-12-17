<script lang="ts">
  // Tip dne: krátká rada k programu, s možností vypnout tipy při spuštění.
  import { untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import { nextTipIndex, openHelp, setTipsAtStart, tipsAtStart } from "./help";
  import { texts, tips } from "./texts";

  let { onclose }: { onclose: () => void } = $props();

  let index = $state(untrack(() => nextTipIndex(tips.length)));
  let atStart = $state(tipsAtStart());

  function move(step: number) {
    index = (index + step + tips.length) % tips.length;
    localStorage.setItem("tipIndex", String(index));
  }
</script>

<Modal title={texts.tipTitle} {onclose}>
  <div class="tip">
    <span class="bulb" aria-hidden="true">💡</span>
    <p>{tips[index]}</p>
  </div>
  <p class="muted small">{texts.tipCounter(index + 1, tips.length)}</p>
  <label class="small">
    <input type="checkbox" bind:checked={atStart} onchange={() => setTipsAtStart(atStart)} />
    {texts.showAtStart}
  </label>
  {#snippet footer()}
    <button class="link" onclick={() => openHelp("")}>{texts.moreHelp}</button>
    <button onclick={() => move(-1)}>{texts.previous}</button>
    <button onclick={() => move(1)}>{texts.next}</button>
    <button class="primary" onclick={onclose}>{texts.close}</button>
  {/snippet}
</Modal>

<style>
  .tip { display: flex; gap: 0.75rem; align-items: flex-start; max-width: 30rem; }
  .bulb { font-size: 1.8rem; line-height: 1; }
  .tip p { margin: 0; font-size: 1.05rem; }
</style>
