<script lang="ts">
  // O programu: verze, autor, licence a odkazy (v Ancestry 1 „O programu“ a „Podpořte Ancestry“).
  import { invoke } from "@tauri-apps/api/core";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Modal from "$lib/Modal.svelte";
  import type { AppInfo } from "$lib/types";
  import type { FeatureProps } from "../types";

  let { onclose }: FeatureProps = $props();
  let info = $state<AppInfo | null>(null);
  invoke<AppInfo>("app_info").then((i) => (info = i)).catch(() => null);

  const WEB = "https://ancestry.nethar.cz/";
</script>

<Modal title="O programu" {onclose}>
  <div class="about">
    <img src="/favicon.svg" alt="" width="56" height="56" />
    <div>
      <h3>Ancestry 2</h3>
      <p class="muted small">verze {info?.app_version ?? "…"}</p>
      <p>Program pro rodokmeny. Autor: Martin „Nethar“ Doležal.</p>
      <p class="small">Svobodný software pod licencí GNU GPL verze 3 nebo novější. Program je zdarma.</p>
      <p>
        <button class="link" onclick={() => openUrl(WEB)}>ancestry.nethar.cz</button>
      </p>
    </div>
  </div>
  {#snippet footer()}
    <button class="primary" onclick={onclose}>Zavřít</button>
  {/snippet}
</Modal>

<style>
  .about { display: flex; gap: 1rem; align-items: flex-start; }
  h3 { margin: 0; }
  p { margin: 0.3rem 0; }
</style>
