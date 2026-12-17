<script lang="ts">
  // Položka nabídky „Nápověda“: otevře nápovědu a hned se zavře.
  import { onMount } from "svelte";
  import type { FeatureProps } from "../types";
  import { openHelp } from "./help";

  let { onclose }: FeatureProps = $props();
  onMount(() => {
    openHelp("");
    onclose();
  });
</script>
