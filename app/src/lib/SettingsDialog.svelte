<script lang="ts">
  // Nastavení programu: jazyk, vlastní texty na klávesách F9–F12 a oddíly funkcí
  // (features/<funkce>/index.ts exportuje `settings`).
  import Modal from "./Modal.svelte";
  import { SNIPPET_KEYS, loadSnippets, saveSnippets } from "./snippets";
  import { settingsSections } from "./features/registry";
  import { LANGUAGES, language, preferredLanguage, setLanguage, t, type Lang } from "./i18n";

  let { onclose }: { onclose: () => void } = $props();
  let snippets = $state(loadSnippets());
  // jazyk se přepne hned jako náhled; uloží se až tlačítkem Uložit, Zrušit vrátí původní
  const original = language();
  let lang = $state<Lang>(original);
  const savers: (() => void | Promise<void>)[] = [];

  function cancel() {
    if (language() !== original) setLanguage(original, false);
    onclose();
  }

  async function done() {
    saveSnippets($state.snapshot(snippets));
    for (const save of savers) await save();
    if (lang !== preferredLanguage()) setLanguage(lang);
    onclose();
  }
</script>

<Modal title={t().settings.title} onclose={cancel}>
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
    <button onclick={cancel}>{t().common.cancel}</button>
    <button class="primary" onclick={done}>{t().common.save}</button>
  {/snippet}
</Modal>

<style>
  h3 { margin: 0 0 0.3rem; font-size: 1rem; }
  h3:not(:first-child), .feature-settings h3 { margin-top: 1rem; }
  select { margin-bottom: 0.3rem; }
  .grid { display: grid; grid-template-columns: auto 1fr; gap: 0.4rem 0.6rem; align-items: center; margin-top: 0.6rem; }
  kbd { font-family: inherit; border: 1px solid var(--border); border-radius: 0.3rem; padding: 0.05rem 0.35rem; font-size: 0.85rem; }
</style>
