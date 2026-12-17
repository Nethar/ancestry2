<script lang="ts">
  // Heslo k rodokmenu: nastavení, změna a zrušení. Rodokmen se šifruje celý
  // (SQLCipher) i se zálohami; zapomenuté heslo nejde obnovit.
  import { invoke } from "@tauri-apps/api/core";
  import Modal from "$lib/Modal.svelte";
  import type { UiError } from "$lib/types";
  import type { FeatureProps } from "../types";
  import { texts } from "./texts";

  let { app, onclose }: FeatureProps = $props();

  interface PasswordState {
    protected: boolean;
    saved: boolean;
  }

  let status = $state<PasswordState | null>(null);
  let current = $state("");
  let next = $state("");
  let repeat = $state("");
  let error = $state("");
  let busy = $state(false);
  let confirmingRemove = $state(false);

  invoke<PasswordState>("password_state")
    .then((s) => (status = s))
    .catch((e) => (error = (e as UiError).message ?? String(e)));

  const tooShort = $derived(next.length > 0 && next.length < 8);

  async function apply(password: string | null) {
    error = "";
    if (password !== null) {
      if (!password) return void (error = texts.empty);
      if (password !== repeat) return void (error = texts.mismatch);
    }
    busy = true;
    try {
      const was = status?.protected ?? false;
      status = await invoke<PasswordState>("set_tree_password", {
        current: was ? current : null,
        password,
      });
      app.notify(password === null ? texts.doneRemoved : was ? texts.doneChanged : texts.doneSet);
      onclose();
    } catch (e) {
      const err = e as UiError;
      error = err.code === "wrong_password" ? texts.wrongCurrent : (err.message ?? String(e));
    } finally {
      busy = false;
      confirmingRemove = false;
    }
  }
</script>

<Modal title={texts.title} {onclose}>
  <div class="password-dialog">
    <p>{texts.intro}</p>
    <p class="warning" role="alert">{texts.warning}</p>
    {#if status}
      <p><strong>{status.protected ? texts.protectedNow : texts.unprotectedNow}</strong></p>
      {#if !status.saved}<p class="muted small">{texts.unsavedNote}</p>{/if}
      <form
        onsubmit={(e) => {
          e.preventDefault();
          apply(next);
        }}
      >
        {#if status.protected}
          <label>
            {texts.current}
            <input type="password" name="current" bind:value={current} autocomplete="current-password" />
          </label>
        {/if}
        <label>
          {texts.newPassword}
          <input type="password" name="new" bind:value={next} autocomplete="new-password" />
        </label>
        <label>
          {texts.repeat}
          <input type="password" name="repeat" bind:value={repeat} autocomplete="new-password" />
        </label>
        {#if tooShort}<p class="muted small">{texts.short}</p>{/if}
        {#if error}<p class="error-text">{error}</p>{/if}
        <div class="actions">
          {#if status.protected}
            <button type="button" disabled={busy} onclick={() => (confirmingRemove = true)}>{texts.remove}</button>
          {/if}
          <button type="submit" class="primary" disabled={busy}>
            {status.protected ? texts.change : texts.set}
          </button>
        </div>
      </form>
      {#if confirmingRemove}
        <div class="confirm">
          <p>{texts.confirmRemove}</p>
          <button onclick={() => (confirmingRemove = false)}>{texts.cancel}</button>
          <button class="primary" disabled={busy} onclick={() => apply(null)}>{texts.remove}</button>
        </div>
      {/if}
    {:else if error}
      <p class="error-text">{error}</p>
    {/if}
  </div>
  {#snippet footer()}
    <button onclick={onclose}>{texts.close}</button>
  {/snippet}
</Modal>

<style>
  .password-dialog { max-width: 30rem; }
  .warning {
    border-left: 4px solid #c0392b;
    background: color-mix(in srgb, #c0392b 10%, transparent);
    padding: 0.5rem 0.75rem;
  }
  form { display: grid; gap: 0.5rem; }
  label { display: grid; gap: 0.2rem; }
  .actions { display: flex; justify-content: flex-end; gap: 0.5rem; }
  .confirm { margin-top: 0.75rem; padding: 0.5rem 0.75rem; border: 1px solid var(--border); }
</style>
