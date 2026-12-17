<script lang="ts">
  // Přiřazení už vložených fotek a souborů osobě (v Ancestry 1 „Přiřadit vloženou“).
  import Modal from "$lib/Modal.svelte";
  import MediaThumb from "./MediaThumb.svelte";
  import { api, caption, errorText, KIND_LABELS, personsLabel, type MediaItem } from "./api";

  let {
    personName,
    exclude,
    onassign,
    onclose,
  }: {
    personName: string;
    /** Média, která osoba už má. */
    exclude: number[];
    onassign: (ids: number[]) => Promise<boolean>;
    onclose: () => void;
  } = $props();

  let all = $state<MediaItem[] | null>(null);
  let error = $state("");
  let query = $state("");
  let kind = $state("");
  let chosen = $state<number[]>([]);

  $effect(() => {
    api.all().then(
      (items) => (all = items.filter((m) => !exclude.includes(m.id))),
      (e) => (error = errorText(e)),
    );
  });

  function fold(s: string): string {
    return s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
  }

  const list = $derived(
    (all ?? []).filter(
      (m) =>
        (!kind || m.kind === kind) &&
        (!query.trim() || fold(`${m.title} ${m.year} ${m.comment}`).includes(fold(query.trim()))),
    ),
  );

  function toggle(id: number) {
    chosen = chosen.includes(id) ? chosen.filter((x) => x !== id) : [...chosen, id];
  }
</script>

<Modal title={`Přiřadit osobě ${personName}`} {onclose} wide>
  <div class="filter">
    <!-- svelte-ignore a11y_autofocus -->
    <input type="search" bind:value={query} placeholder="Hledat podle názvu, roku, komentáře…" autofocus />
    <select bind:value={kind} aria-label="Druh">
      <option value="">vše</option>
      {#each ["photo", "document", "file", "portrait"] as k}<option value={k}>{KIND_LABELS[k]}</option>{/each}
    </select>
  </div>
  {#if error}
    <p class="error">{error}</p>
  {:else if all === null}
    <p class="muted">Načítám…</p>
  {:else if !list.length}
    <p class="muted">{all.length ? "Nic nevyhovuje." : "V rodokmenu zatím nejsou žádné další fotky ani soubory."}</p>
  {:else}
    <div class="grid">
      {#each list as m (m.id)}
        <button class="tile" class:on={chosen.includes(m.id)} onclick={() => toggle(m.id)} aria-pressed={chosen.includes(m.id)}>
          <span class="thumb"><MediaThumb item={m} /></span>
          <span class="name">{caption(m)}</span>
          <span class="muted tiny">{m.persons ? personsLabel(m.persons) : "bez osoby"}</span>
        </button>
      {/each}
    </div>
  {/if}
  {#snippet footer()}
    <button onclick={onclose}>Zrušit</button>
    <button
      class="primary"
      disabled={!chosen.length}
      onclick={async () => {
        if (await onassign(chosen)) onclose();
      }}>Přiřadit{chosen.length > 1 ? ` (${chosen.length})` : ""}</button
    >
  {/snippet}
</Modal>

<style>
  .filter { display: flex; gap: 0.5rem; margin-bottom: 0.75rem; }
  .filter input { flex: 1; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(8.5rem, 1fr)); gap: 0.6rem; max-height: 60vh; overflow-y: auto; }
  .tile { display: flex; flex-direction: column; gap: 0.25rem; padding: 0.3rem; text-align: left; font-size: 0.8rem; }
  .tile.on { border-color: var(--accent); box-shadow: 0 0 0 2px var(--accent); }
  .thumb { display: block; aspect-ratio: 4 / 3; overflow: hidden; border-radius: 0.25rem; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .muted { color: var(--muted); }
  .tiny { font-size: 0.75rem; }
  .error { color: #c0392b; }
</style>
