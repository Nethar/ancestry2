<script lang="ts">
  // Odkaz na příbuzného: kliknutím se přejde na jeho kartu.
  import { displayName, lifespan, mediaUrl } from "./labels";
  import type { PersonRef } from "./types";

  let {
    person,
    onselect,
    note = "",
    large = false,
  }: { person: PersonRef; onselect: (id: number) => void; note?: string; large?: boolean } = $props();
</script>

<button class="chip {person.sex}" class:large onclick={() => onselect(person.id)} title="Přejít na kartu osoby">
  {#if large}
    <span class="avatar">
      {#if person.portrait}<img src={mediaUrl(person.portrait)} alt="" />{/if}
    </span>
  {/if}
  <span class="text">
    <span class="name">{displayName(person)}</span>
    {#if lifespan(person) || note}
      <span class="meta">{[note, lifespan(person)].filter(Boolean).join(" · ")}</span>
    {/if}
  </span>
</button>

<style>
  .chip {
    display: inline-flex; align-items: center; gap: 0.5rem; text-align: left;
    padding: 0.35rem 0.6rem; border: 1px solid var(--border); border-left: 3px solid #9aa1ab;
    border-radius: 0.4rem; background: var(--panel); color: inherit; font: inherit; cursor: pointer;
    min-width: 0;
  }
  .chip:hover { background: color-mix(in srgb, var(--accent) 8%, var(--panel)); }
  .chip.Male { border-left-color: #4a86e8; }
  .chip.Female { border-left-color: #e06c9f; }
  .large { width: 100%; padding: 0.5rem 0.7rem; }
  .avatar {
    flex: none; width: 2.4rem; height: 2.4rem; border-radius: 50%; overflow: hidden;
    background: color-mix(in srgb, var(--muted) 25%, transparent);
  }
  .avatar img { width: 100%; height: 100%; object-fit: cover; }
  .text { display: flex; flex-direction: column; min-width: 0; }
  .name { font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .meta { font-size: 0.8rem; color: var(--muted); }
</style>
