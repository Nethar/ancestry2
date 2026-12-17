<script lang="ts">
  // Portrét ve formuláři osoby: vybrat obrázek z disku, použít fotku z rodokmenu,
  // odebrat nebo uložit na disk. Změna se provede až s uložením osoby (jde vrátit Zpět).
  import type { PersonData } from "$lib/types";
  import MediaThumb from "./MediaThumb.svelte";
  import {
    api,
    caption,
    errorText,
    fileName,
    imageUrl,
    isViewable,
    pickFiles,
    pickSavePath,
    prefs,
    savePrefs,
    type MediaItem,
  } from "./api";

  let { data = $bindable() }: { data: PersonData } = $props();

  const original = data.person?.portrait ?? null;
  let preview = $state<string | null>(null);
  let error = $state("");
  let choosing = $state<MediaItem[] | null>(null);
  let link = $state(prefs().link);

  /** Co se teď ve formuláři zobrazuje. */
  const shown = $derived.by((): { kind: "none" } | { kind: "media"; id: number } | { kind: "file"; path: string } => {
    const change = data.portrait;
    if (change === "remove") return { kind: "none" };
    if (change && typeof change === "object" && "media" in change) return { kind: "media", id: change.media };
    if (change && typeof change === "object" && "file" in change) return { kind: "file", path: change.file.path };
    return original !== null ? { kind: "media", id: original } : { kind: "none" };
  });

  $effect(() => {
    const s = shown;
    if (s.kind !== "file") return;
    let url: string | null = null;
    api.preview(s.path).then(
      (bytes) => {
        url = URL.createObjectURL(new Blob([bytes]));
        preview = url;
      },
      (e) => (error = errorText(e)),
    );
    return () => {
      if (url) URL.revokeObjectURL(url);
      preview = null;
    };
  });

  async function pick() {
    error = "";
    const [path] = await pickFiles(true, false);
    if (path) data.portrait = { file: { path, link } };
  }

  async function chooseFromTree() {
    error = "";
    try {
      const own = data.person ? await api.ofPerson(data.person.id) : [];
      const all = await api.all();
      const ownIds = new Set(own.map((m) => m.id));
      // nejdřív fotky osoby, pak ostatní obrázky v rodokmenu
      choosing = [...own, ...all.filter((m) => !ownIds.has(m.id))].filter(isViewable);
    } catch (e) {
      error = errorText(e);
    }
  }

  async function saveToDisk() {
    if (shown.kind !== "media") return;
    const id = shown.id;
    const path = await pickSavePath("portrét", "jpg");
    if (path) await api.save(id, path).catch((e) => (error = errorText(e)));
  }

  function setLink(v: boolean) {
    link = v;
    savePrefs({ link: v });
    if (data.portrait && typeof data.portrait === "object" && "file" in data.portrait) {
      data.portrait = { file: { path: data.portrait.file.path, link: v } };
    }
  }
</script>

<div class="portrait-editor">
  <div class="frame">
    {#if shown.kind === "media"}
      <img src={imageUrl(shown.id)} alt="Portrét" />
    {:else if shown.kind === "file" && preview}
      <img src={preview} alt="Nový portrét" />
    {:else}
      <span class="empty">bez portrétu</span>
    {/if}
  </div>
  <div class="actions">
    <span class="label">Portrét</span>
    <button class="link" onclick={pick}>{shown.kind === "none" ? "Vybrat obrázek…" : "Změnit…"}</button>
    <button class="link" onclick={chooseFromTree}>Z fotek v rodokmenu…</button>
    {#if shown.kind !== "none"}
      <button class="link" onclick={() => (data.portrait = "remove")}>Odebrat</button>
    {/if}
    {#if shown.kind === "media" && data.portrait == null}
      <button class="link" onclick={saveToDisk}>Uložit na disk…</button>
    {/if}
    {#if data.portrait != null}
      <button class="link" onclick={() => (data.portrait = null)}>Vrátit původní</button>
    {/if}
    {#if shown.kind === "file"}
      <span class="muted small" title={shown.path}>{fileName(shown.path)}</span>
      <label class="small"><input type="checkbox" checked={link} onchange={(e) => setLink(e.currentTarget.checked)} /> jen odkazem</label>
    {/if}
    {#if error}<span class="error small">{error}</span>{/if}
  </div>
</div>

{#if choosing}
  <div class="chooser">
    <div class="chooser-head">
      <span class="label">Vyberte fotku pro portrét</span>
      <button class="link" onclick={() => (choosing = null)}>Zavřít</button>
    </div>
    {#if !choosing.length}
      <p class="muted small">V rodokmenu nejsou žádné obrázky.</p>
    {:else}
      <div class="grid">
        {#each choosing as m (m.id)}
          <button
            class="tile"
            title={caption(m)}
            onclick={() => {
              data.portrait = m.id === original ? null : { media: m.id };
              choosing = null;
            }}><MediaThumb item={m} /></button
          >
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .portrait-editor { display: flex; gap: 0.75rem; align-items: center; }
  .frame {
    flex: none; width: 4.5rem; height: 5.6rem; border-radius: 0.4rem; overflow: hidden; display: grid; place-items: center;
    background: color-mix(in srgb, var(--muted) 18%, transparent);
  }
  .frame img { width: 100%; height: 100%; object-fit: cover; }
  .empty { font-size: 0.7rem; color: var(--muted); text-align: center; }
  .actions { display: flex; flex-wrap: wrap; gap: 0.3rem 0.9rem; align-items: center; }
  .label { color: var(--muted); font-size: 0.85rem; width: 100%; }
  .link { border: none; background: transparent; color: var(--accent); padding: 0; font-size: 0.85rem; }
  .chooser { margin-top: 0.5rem; padding: 0.5rem; border: 1px solid var(--border); border-radius: 0.4rem; }
  .chooser-head { display: flex; justify-content: space-between; margin-bottom: 0.4rem; }
  .chooser-head .label { width: auto; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(4.5rem, 1fr)); gap: 0.4rem; max-height: 14rem; overflow-y: auto; }
  .tile { padding: 0; aspect-ratio: 4 / 5; overflow: hidden; }
  .muted { color: var(--muted); }
  .small { font-size: 0.8rem; }
  .error { color: #c0392b; }
</style>
