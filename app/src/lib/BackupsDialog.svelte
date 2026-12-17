<script lang="ts">
  // Zálohy rodokmenu: seznam, obnovení a složka záloh. Při poškozeném souboru
  // se otevře samo a nabídne obnovení z poslední zálohy.
  import { invoke } from "@tauri-apps/api/core";
  import Modal from "./Modal.svelte";

  interface BackupInfo {
    path: string;
    created: string;
    size: number;
  }

  let {
    path,
    damaged = false,
    onrestored,
    onclose,
  }: {
    path: string;
    damaged?: boolean;
    onrestored: (path: string) => void;
    onclose: () => void;
  } = $props();

  let backups = $state<BackupInfo[]>([]);
  let loaded = $state(false);
  let error = $state("");
  let confirming = $state<BackupInfo | null>(null);
  /** Záloha chráněná heslem čeká na zadání hesla. */
  let askPassword = $state<BackupInfo | null>(null);
  let password = $state("");

  $effect(() => {
    invoke<BackupInfo[]>("list_backups", { path }).then((b) => {
      backups = b;
      loaded = true;
    });
  });

  /** Čas zálohy (uložený v UTC) v místním čase. */
  function local(created: string) {
    return new Date(created.replace(" ", "T") + "Z").toLocaleString("cs-CZ");
  }

  async function restore(b: BackupInfo, pw: string | null = null) {
    error = "";
    try {
      await invoke("restore_backup", { backup: b.path, path, password: pw });
      onrestored(path);
    } catch (e) {
      const err = e as { code?: string; message?: string };
      if (err.code === "password_required" || err.code === "wrong_password") {
        confirming = null;
        askPassword = b;
        if (err.code === "wrong_password") error = "Heslo k záloze není správné.";
      } else {
        error = err.message ?? String(e);
      }
    }
  }
</script>

<Modal title={damaged ? "Rodokmen je poškozený" : "Zálohy rodokmenu"} {onclose}>
  {#if damaged}
    <p>Soubor <strong>{path.split(/[\\/]/).pop()}</strong> nejde bezpečně otevřít, je poškozený.
      Obnovte ho prosím ze zálohy. Poškozený soubor se neztratí, odloží se mezi zálohy.</p>
  {:else}
    <p class="muted small">Program zálohuje rodokmen při každém otevření a během práce každých 15 minut.
      Drží posledních 10 záloh a k tomu jednu zálohu z každého z posledních 30 dnů.</p>
  {/if}
  {#if error}<p class="error-text">{error}</p>{/if}
  {#if loaded && backups.length === 0}
    <p class="muted">Pro tento rodokmen zatím žádné zálohy nejsou.</p>
  {:else}
    <ul class="list">
      {#each backups as b, i (b.path)}
        <li>
          <span>{local(b.created)}{#if i === 0} <span class="muted small">(nejnovější)</span>{/if}</span>
          <span class="muted small">{(b.size / 1e6).toFixed(1)} MB</span>
          <button onclick={() => (damaged ? restore(b) : (confirming = b))}>Obnovit</button>
        </li>
      {/each}
    </ul>
  {/if}
  {#if askPassword}
    <form
      class="confirm"
      onsubmit={(e) => {
        e.preventDefault();
        restore(askPassword!, password);
      }}
    >
      <p>Záloha z {local(askPassword.created)} je chráněná heslem. Zadejte heslo, které rodokmen měl v době zálohy.</p>
      <!-- svelte-ignore a11y_autofocus -->
      <input type="password" name="backup-password" bind:value={password} placeholder="Heslo" autofocus />
      <button type="button" onclick={() => (askPassword = null)}>Zrušit</button>
      <button type="submit" class="primary">Obnovit</button>
    </form>
  {/if}
  {#if confirming}
    <div class="confirm">
      <p>Obnovit rodokmen do stavu z {local(confirming.created)}? Současný stav se předtím odloží mezi zálohy, takže se k němu můžete vrátit.</p>
      <button onclick={() => (confirming = null)}>Ne</button>
      <button class="primary" onclick={() => restore(confirming!)}>Obnovit</button>
    </div>
  {/if}
  {#snippet footer()}
    <button onclick={() => invoke("open_backups_folder", { path })}>Otevřít složku záloh</button>
    <span style="flex: 1"></span>
    <button onclick={onclose}>Zavřít</button>
  {/snippet}
</Modal>

<style>
  .list { list-style: none; padding: 0; margin: 0.5rem 0; max-height: 20rem; overflow: auto; }
  .list li { display: flex; align-items: center; gap: 0.75rem; padding: 0.3rem 0; border-bottom: 1px solid var(--border); }
  .list li > span:first-child { flex: 1; }
  .confirm { margin-top: 0.75rem; padding: 0.6rem; border: 1px solid var(--accent); border-radius: 0.4rem; }
  .confirm p { margin: 0 0 0.5rem; }
</style>
