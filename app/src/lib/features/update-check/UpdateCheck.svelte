<script lang="ts">
  // Ruční kontrola nové verze (v Ancestry 1 „Zkontrolovat nejnovější verzi“).
  // Program kontroluje i sám po spuštění; tady je kontrola na požádání s výsledkem.
  import { invoke } from "@tauri-apps/api/core";
  import { check, type Update } from "@tauri-apps/plugin-updater";
  import { relaunch } from "@tauri-apps/plugin-process";
  import Modal from "$lib/Modal.svelte";
  import type { AppInfo } from "$lib/types";
  import type { FeatureProps } from "../types";

  let { app, onclose }: FeatureProps = $props();

  let current = $state("");
  let status = $state<"checking" | "latest" | "available" | "failed">("checking");
  let update = $state<Update | null>(null);
  let failure = $state("");
  let progress = $state<string | null>(null);

  invoke<AppInfo>("app_info").then((i) => (current = i.app_version)).catch(() => null);
  check()
    .then((u) => {
      update = u;
      status = u ? "available" : "latest";
    })
    .catch((e) => {
      failure = String(e);
      status = "failed";
    });

  async function install() {
    if (!update || !(await app.confirmDiscard())) return;
    try {
      let total = 0;
      let done = 0;
      progress = "Stahuji…";
      await update.downloadAndInstall((e) => {
        if (e.event === "Started") total = e.data.contentLength ?? 0;
        else if (e.event === "Progress") {
          done += e.data.chunkLength;
          if (total) progress = `Stahuji… ${Math.round((done / total) * 100)} %`;
        } else if (e.event === "Finished") progress = "Instaluji…";
      });
      await relaunch();
    } catch (e) {
      progress = null;
      failure = String(e);
      status = "failed";
    }
  }
</script>

<Modal title="Aktualizace" {onclose}>
  <p class="muted small">Nainstalovaná verze: {current || "…"}</p>
  {#if status === "checking"}
    <p>Zjišťuji, zda je k dispozici nová verze…</p>
  {:else if status === "latest"}
    <p>Máte nejnovější verzi.</p>
  {:else if status === "available" && update}
    <p>K dispozici je nová verze <strong>{update.version}</strong>.</p>
    {#if update.body}<p class="notes small">{update.body}</p>{/if}
    <p class="small">Program si ji stáhne, nainstaluje a znovu se spustí. Otevřený rodokmen zůstane uložený.</p>
  {:else}
    <p>Novou verzi se nepodařilo zjistit. Zkontrolujte připojení k internetu a zkuste to znovu.</p>
    {#if failure}<p class="muted small">{failure}</p>{/if}
  {/if}
  {#snippet footer()}
    {#if status === "available"}
      <button onclick={onclose} disabled={!!progress}>Později</button>
      <button class="primary" onclick={install} disabled={!!progress}>{progress ?? "Aktualizovat"}</button>
    {:else}
      <button class="primary" onclick={onclose}>Zavřít</button>
    {/if}
  {/snippet}
</Modal>

<style>
  p { margin: 0.4rem 0; }
  .notes { white-space: pre-wrap; max-height: 12rem; overflow: auto; }
</style>
