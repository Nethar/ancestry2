<script lang="ts">
  // Oddíl okna Nastavení: výběr motivu. Kliknutí motiv hned ukáže jako náhled,
  // uloží se tlačítkem Uložit; Zrušit (zavření bez uložení) vrátí původní.
  import { onDestroy, untrack } from "svelte";
  import type { SettingsProps } from "../types";
  import { THEMES, applyTheme, savedTheme, saveTheme, type Theme } from "./theme";
  import { tx } from "./texts";

  let { onsave }: SettingsProps = $props();
  const original = savedTheme();
  let theme = $state<Theme>(original);
  let saved = false;

  untrack(() => onsave)(() => {
    saved = true;
    saveTheme(theme);
  });
  onDestroy(() => {
    if (!saved) applyTheme(original);
  });

  function pick(t: Theme) {
    theme = t;
    applyTheme(t);
  }
</script>

<div class="themes" role="radiogroup" aria-label={tx().title}>
  {#each THEMES as th (th)}
    <button
      type="button"
      role="radio"
      aria-checked={theme === th}
      class="theme"
      class:on={theme === th}
      data-theme-option={th}
      onclick={() => pick(th)}
    >
      <span class="sample {th}" aria-hidden="true">
        <span class="bar"></span>
        <span class="box"><span class="name">{tx().sample}</span><span class="line"></span></span>
      </span>
      <span class="label">{tx().names[th]}</span>
      <span class="hint">{tx().hints[th]}</span>
    </button>
  {/each}
</div>
<p class="muted small">{tx().darkHint}</p>

<style>
  .themes { display: grid; grid-template-columns: repeat(auto-fit, minmax(9.5rem, 1fr)); gap: 0.5rem; margin: 0.3rem 0; }
  .theme {
    display: flex; flex-direction: column; align-items: stretch; gap: 0.3rem; text-align: left;
    padding: 0.5rem; border: var(--line) solid var(--border); border-radius: var(--radius-lg); background: var(--panel);
  }
  .theme.on { border-color: var(--accent); box-shadow: 0 0 0 2px color-mix(in srgb, var(--accent) 35%, transparent); }
  .label { font-weight: 600; }
  .hint { font-size: 0.8rem; color: var(--muted); }
  .muted { color: var(--muted); }
  .small { font-size: 0.85rem; }
  /* malý náhled motivu: lišta a box osoby v jeho barvách a písmu (barvy napevno,
     aby se náhledy nepřebarvovaly podle právě zvoleného motivu) */
  .sample { display: block; height: 3.6rem; border-radius: 6px; overflow: hidden; position: relative; border: 1px solid #0002; }
  .bar { display: block; height: 0.9rem; }
  .box {
    position: absolute; left: 0.6rem; right: 0.6rem; top: 1.4rem; padding: 0.25rem 0.4rem; display: flex; flex-direction: column; gap: 0.2rem;
    border-left: 3px solid; border-radius: 4px;
  }
  .name { font-size: 0.8rem; font-weight: 600; line-height: 1; }
  .line { display: block; height: 0.3rem; width: 60%; border-radius: 2px; }
  .default { background: #f2f4f8; }
  .default .bar { background: #fff; box-shadow: 0 1px 0 #e1e6ee; }
  .default .box { background: #fff; border-color: #3b7cf0; color: #1b2230; box-shadow: 0 1px 3px #14203c22; }
  .default .line { background: #d6deeb; }
  .kronika { background: #f6f1e7; }
  .kronika .bar { background: #fbf7ef; box-shadow: 0 1px 0 #e2d8c6; }
  .kronika .box { background: #fffdf8; border-color: #5a7fb5; color: #2a241c; font-family: "Source Serif 4 Variable", Georgia, serif; box-shadow: 0 0 0 1px #e2d8c6; }
  .kronika .line { background: #e2d8c6; }
  .citelny { background: #fff; }
  .citelny .bar { background: #fff; border-bottom: 2px solid #000; }
  .citelny .box { background: #fff; border: 1.5px solid #3a404a; border-left: 5px solid #0b47c9; color: #000; }
  .citelny .name { font-size: 0.95rem; }
  .citelny .line { background: #3a404a; }
</style>
