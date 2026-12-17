<script lang="ts">
  // Po spuštění programu předá jádru uložené meze kontrol.
  import { onMount } from "svelte";
  import type { BackgroundProps } from "../types";
  import { applyLimits, loadLimits } from "./limits";

  let _props: BackgroundProps = $props();
  onMount(() => {
    void applyLimits(loadLimits());
  });
</script>
