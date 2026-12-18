<script lang="ts">
  // Nastavení programu: jazyk, vlastní texty na klávesách F9–F12 a oddíly funkcí
  // (features/<funkce>/index.ts exportuje `settings`).
  import Modal from "./Modal.svelte";
  import { SNIPPET_KEYS, loadSnippets, saveSnippets } from "./snippets";
  import { settingsSections } from "./features/registry";
  import { LANGUAGES, language, preferredLanguage, setLanguage, t, type Lang } from "./i18n";

  let { onclose }: { onclose: () => void } = $props();
  let snippets = $state(loadSnippets());
  // Jako ostatní okna s úpravami se nastavení uloží při zavření okna (Zavřít, křížek,
  // Esc, klik mimo okno); jazyk se přepne hned.
  let lang = $state<Lang>(language());
  const savers: (() => void | Promise<void>)[] = [];

  let closing = false;
  async function done() {
    if (closing) return;
    closing = true;
    try {
      saveSnippets($state.snapshot(snippets));
      for (const save of savers) await save();
      if (lang !== preferredLanguage()) setLanguage(lang);
    } finally {
      onclose();
    }
  }
</script>

<Modal title={t().settings.title} onclose={done}>
  <h3><label for="settings-language">{t().settings.language}</label></h3>
  <select id="settings-language" bind:value={lang} onchange={() => setLanguage(lang, false)}>
    {#each LANGUAGES as l (l.code)}<option value={l.code}>{l.name}</option>{/each}
  </select>
  <p class="muted small">{t().settings.languageHint}</p>

  <h3>{t().settings.snippetsTitle}</h3>
  <p class="muted small">{t().settings.snippetsHint}</p>
  <div class="grid">
    {#each SNIPPET_KEYS as key, i (key)}
      <label for="snippet-{key}"><kbd>{key}</kbd></label>
      <input id="snippet-{key}" bind:value={snippets[i]} placeholder={t().settings.notFilled} />
    {/each}
  </div>

  {#each settingsSections as section (section.id)}
    <section class="feature-settings" data-settings={section.id}>
      <h3>{section.label}</h3>
      <section.component onsave={(save) => savers.push(save)} />
    </section>
  {/each}
  {#snippet footer()}
    <button class="primary" onclick={done}>{t().common.close}</button>
  {/snippet}
</Modal>

<style>
  h3 { margin: 0 0 0.3rem; font-size: 1rem; }
  h3:not(:first-child), .feature-settings h3 { margin-top: 1rem; }
  select { margin-bottom: 0.3rem; }
  .grid { display: grid; grid-template-columns: auto 1fr; gap: 0.4rem 0.6rem; align-items: center; margin-top: 0.6rem; }
  kbd { font-family: inherit; border: 1px solid var(--border); border-radius: 0.3rem; padding: 0.05rem 0.35rem; font-size: 0.85rem; }
</style>
