<script lang="ts">
  // Na pozadí: klávesa F1 otevře nápovědu k aktuálnímu oknu; při spuštění tip dne.
  import { onMount } from "svelte";
  import type { BackgroundProps } from "../types";
  import { openHelp, shouldShowTipAtStart } from "./help";
  import TipDialog from "./TipDialog.svelte";

  let _: BackgroundProps = $props();
  let showTip = $state(false);

  function onkeydown(e: KeyboardEvent) {
    if (e.key !== "F1") return;
    e.preventDefault();
    openHelp();
  }

  onMount(() => {
    // tip až po chvíli, aby nepřekážel otevírání rodokmenu
    const t = setTimeout(async () => {
      if (!document.querySelector("[aria-modal]") && (await shouldShowTipAtStart())) showTip = true;
    }, 800);
    return () => clearTimeout(t);
  });
</script>

<svelte:window {onkeydown} />

{#if showTip}
  <TipDialog onclose={() => (showTip = false)} />
{/if}
