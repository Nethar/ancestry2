<script lang="ts">
  // Tlačítko „Sloučit s…“ na kartě osoby: stejné okno, začíná výběrem druhé osoby.
  import type { FeatureProps } from "../types";
  import DuplicatesDialog from "./DuplicatesDialog.svelte";

  let { app, onclose }: FeatureProps = $props();
</script>

<DuplicatesDialog {app} {onclose} pickFor={app.selected} />
