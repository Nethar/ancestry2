<script lang="ts">
  // Kontrola celého rodokmenu (v Ancestry 1 „Kontrola rodokmenu“): seznam rozporů,
  // klik přejde na kartu osoby. Výsledek zůstane do další změny rodokmenu.
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import { displayName, lifespan } from "$lib/labels";
  import type { FeatureProps } from "../types";
  import { ISSUE_KINDS, errorText, type TreeIssue } from "../search/api";
  import { lastCheck } from "./state.svelte";

  let { app, onclose }: FeatureProps = $props();
  let busy = $state(false);
  let error = $state("");

  async function run() {
    busy = true;
    error = "";
    try {
      lastCheck.issues = await invoke<TreeIssue[]>("check_tree");
      lastCheck.version = app.version;
    } catch (e) {
      error = errorText(e);
    } finally {
      busy = false;
    }
  }
  untrack(() => {
    if (lastCheck.version !== app.version || !lastCheck.issues) run();
  });

  const counts = $derived.by(() => {
    const c = new Map<string, number>();
    for (const i of lastCheck.issues ?? []) c.set(i.kind, (c.get(i.kind) ?? 0) + 1);
    return c;
  });
  const shown = $derived((lastCheck.issues ?? []).filter((i) => !lastCheck.kind || i.kind === lastCheck.kind));
  const people = $derived(new Set((lastCheck.issues ?? []).map((i) => i.person.id)).size);

  function open(id: number) {
    app.go(id);
    onclose();
  }
</script>

<Modal title="Kontrola rodokmenu" {onclose} wide>
  {#if busy && !lastCheck.issues}
    <p class="muted">Kontroluji…</p>
  {:else if error}
    <p class="error">{error}</p>
  {:else if lastCheck.issues}
    {#if lastCheck.issues.length === 0}
      <p class="ok">✓ V rodokmenu se nenašly žádné rozpory.</p>
    {:else}
      <div class="row">
        <span>Nalezeno upozornění: <strong>{lastCheck.issues.length}</strong> u {people} {people === 1 ? "osoby" : "osob"}.</span>
        <span class="spacer"></span>
        <select bind:value={lastCheck.kind} aria-label="Druh upozornění">
          <option value="">všechny druhy</option>
          {#each Object.entries(ISSUE_KINDS) as [k, label] (k)}
            {#if counts.get(k)}<option value={k}>{label} ({counts.get(k)})</option>{/if}
          {/each}
        </select>
      </div>
      <ul class="issues">
        {#each shown as i, n (n)}
          <li>
            <button onclick={() => open(i.person.id)} title="Zobrazit kartu osoby">
              <span class="who">
                <span class="sex {i.person.sex}"></span>
                {displayName(i.person)} <span class="muted small">{lifespan(i.person)}</span>
              </span>
              <span class="msg"><span class="kind small">{ISSUE_KINDS[i.kind]}</span> {i.message}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
    <p class="muted small">Kontrolují se data událostí, věk při narození dětí a sňatku, úmrtí před narozením, osoby bez jména, možné duplicity a chybné propojení předků. Přibližná data se berou v úvahu.</p>
  {/if}
  {#snippet footer()}
    <button onclick={run} disabled={busy}>Zkontrolovat znovu</button>
    <button onclick={onclose}>Zavřít</button>
  {/snippet}
</Modal>

<style>
  .row { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.5rem; }
  .spacer { flex: 1; }
  .issues { list-style: none; margin: 0; padding: 0; max-height: 26rem; overflow-y: auto; border: 1px solid var(--border); border-radius: 0.4rem; }
  .issues button {
    width: 100%; text-align: left; border: none; border-radius: 0; background: transparent; padding: 0.4rem 0.6rem;
    display: flex; flex-direction: column; gap: 0.1rem;
  }
  .issues li + li button { border-top: 1px solid var(--border); }
  .issues button:hover { background: color-mix(in srgb, var(--accent) 10%, transparent); }
  .who { display: flex; align-items: center; gap: 0.4rem; font-weight: 600; }
  .msg { font-size: 0.9rem; }
  .kind { display: inline-block; padding: 0 0.35rem; margin-right: 0.3rem; border-radius: 0.3rem; background: #fff3cd; color: #7a5a00; }
  .sex { width: 0.5rem; height: 0.5rem; border-radius: 50%; background: #9aa1ab; }
  .sex.Male { background: #4a86e8; }
  .sex.Female { background: #e06c9f; }
  .muted { color: var(--muted); font-weight: normal; }
  .small { font-size: 0.8rem; }
  .ok { color: #1a7f37; }
  .error { color: #c0392b; }
</style>
