<script lang="ts">
  import { t } from "$lib/i18n";
  import { tx } from "./texts";
  import { tx as stx } from "../search/texts";
  // Kontrola celého rodokmenu (v Ancestry 1 „Kontrola rodokmenu“): seznam rozporů,
  // klik přejde na kartu osoby. Výsledek zůstane do další změny rodokmenu.
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import Panel from "$lib/Panel.svelte";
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

  // přehled zůstává v levém sloupci, vpravo se jen ukáže karta
  function open(id: number) {
    app.go(id);
  }
</script>

<Panel title={tx().title} {onclose}>
  {#if busy && !lastCheck.issues}
    <p class="muted">{tx().checking}</p>
  {:else if error}
    <p class="error">{error}</p>
  {:else if lastCheck.issues}
    {#if lastCheck.issues.length === 0}
      <p class="ok">{tx().allOk}</p>
    {:else}
      <div class="row">
        <span>{tx().found(lastCheck.issues.length, people)}</span>
        <span class="spacer"></span>
        <select bind:value={lastCheck.kind} aria-label={tx().kindLabel}>
          <option value="">{tx().allKinds}</option>
          {#each ISSUE_KINDS as k (k)}
            {#if counts.get(k)}<option value={k}>{stx().issues[k]} ({counts.get(k)})</option>{/if}
          {/each}
        </select>
      </div>
      <ul class="issues">
        {#each shown as i, n (n)}
          <li>
            <button onclick={() => open(i.person.id)} title={tx().showCard}>
              <span class="who">
                <span class="sex {i.person.sex}"></span>
                {displayName(i.person)} <span class="muted small">{lifespan(i.person)}</span>
              </span>
              <span class="msg"><span class="kind small">{stx().issues[i.kind]}</span> {i.message}</span>
            </button>
          </li>
        {/each}
      </ul>
    {/if}
    <p class="muted small">{tx().hint}</p>
  {/if}
  {#snippet footer()}
    <button onclick={run} disabled={busy}>{tx().again}</button>
    <button onclick={onclose}>{t().common.close}</button>
  {/snippet}
</Panel>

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
  .kind { display: inline-block; padding: 0 0.35rem; margin-right: 0.3rem; border-radius: 0.3rem; background: var(--warn-bg); color: var(--warn-ink); }
  .sex { width: 0.5rem; height: 0.5rem; border-radius: 50%; background: var(--unknown); }
  .sex.Male { background: var(--male); }
  .sex.Female { background: var(--female); }
  .muted { color: var(--muted); font-weight: normal; }
  .small { font-size: 0.8rem; }
  .ok { color: var(--ok); }
  .error { color: var(--danger); }
</style>
