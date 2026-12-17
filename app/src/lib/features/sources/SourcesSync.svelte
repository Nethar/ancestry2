<script lang="ts">
  // Na pozadí drží seznam pramenů a osob aktuální podle otevřeného rodokmenu.
  import type { BackgroundProps } from "../types";
  import { reloadSources, sourcesState } from "./state.svelte";

  let { app }: BackgroundProps = $props();

  $effect(() => {
    sourcesState.people = app.people;
  });

  $effect(() => {
    // načíst znovu po každé úpravě a po otevření jiného rodokmenu
    void app.version;
    if (app.tree) reloadSources();
    else sourcesState.list = [];
  });
</script>
