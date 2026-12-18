<script lang="ts">
  import { t } from "$lib/i18n";
  // Přiřazení dětí partnera do svazku (v Ancestry 1 „Přiřadit děti podle partnera“):
  // děti, které má partner nebo tato osoba z jiného svazku či sami.
  import { invoke } from "@tauri-apps/api/core";
  import Modal from "./Modal.svelte";
  import type { PersonCard, PersonRef, Union } from "./types";

  let {
    union,
    person,
    onassign,
    onclose,
  }: {
    union: Union;
    person: PersonRef;
    onassign: (children: number[]) => void;
    onclose: () => void;
  } = $props();

  interface Candidate {
    child: PersonRef;
    /** Druhý rodič dítěte v jeho dosavadním svazku. */
    other: PersonRef | null;
  }

  let candidates = $state<Candidate[] | null>(null);
  let chosen = $state<number[]>([]);

  $effect(() => {
    const ids = [person.id, union.partner?.id].filter((x): x is number => x != null);
    Promise.all(ids.map((id) => invoke<PersonCard | null>("person_card", { id }).catch(() => null))).then((cards) => {
      const inUnion = new Set(union.children.map((c) => c.id));
      const out: Candidate[] = [];
      for (const card of cards) {
        for (const u of card?.unions ?? []) {
          if (u.family_id === union.family_id) continue;
          for (const c of u.children) {
            if (inUnion.has(c.id) || out.some((x) => x.child.id === c.id)) continue;
            out.push({ child: c, other: u.partner });
          }
        }
      }
      candidates = out;
      // děti bez druhého rodiče se přiřadí rovnou, ostatní jen po zaškrtnutí
      chosen = out.filter((c) => !c.other).map((c) => c.child.id);
    });
  });
</script>

<Modal title={t().card.assignChildrenDialog} {onclose}>
  {#if candidates === null}
    <p class="muted">…</p>
  {:else if candidates.length === 0}
    <p>{t().card.noOtherChildren}</p>
  {:else}
    <p class="muted small">{t().card.assignChildrenHint}</p>
    <ul class="list">
      {#each candidates as c (c.child.id)}
        <li>
          <label>
            <input type="checkbox" value={c.child.id} bind:group={chosen} />
            {c.child.name || t().common.noName}
            {#if c.other}<span class="muted small">({t().card.otherParent(c.other.name || t().common.noName)})</span>{/if}
          </label>
        </li>
      {/each}
    </ul>
  {/if}
  {#snippet footer()}
    <button onclick={onclose}>{t().common.cancel}</button>
    <button class="primary" disabled={!chosen.length} onclick={() => onassign($state.snapshot(chosen))}>{t().card.assignChildrenOk(chosen.length)}</button>
  {/snippet}
</Modal>

<style>
  .list { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.35rem; }
</style>
