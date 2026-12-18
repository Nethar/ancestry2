<script lang="ts">
  // Běží na pozadí hlavního okna: jednou za čas samo nabídne okno Podpořte Ancestry.
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import type { BackgroundProps } from "../types";
  import SupportDialog from "./SupportDialog.svelte";
  import { reminderDue } from "./reminder";

  let { app }: BackgroundProps = $props();
  let show = $state(false);

  onMount(() => {
    let timer: ReturnType<typeof setTimeout>;
    const check = async () => {
      const automated = await invoke<boolean>("automated_test").catch(() => false);
      if (!reminderDue(Date.now(), !automated)) return;
      // nepřekážet jinému oknu (Tip dne, heslo k rodokmenu …): zkusit znovu za chvíli
      if (document.querySelector("[aria-modal]")) timer = setTimeout(check, 30000);
      else show = true;
    };
    // až se program po spuštění usadí
    timer = setTimeout(check, 3000);
    return () => clearTimeout(timer);
  });
</script>

{#if show}<SupportDialog {app} onclose={() => (show = false)} />{/if}
