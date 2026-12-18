<script lang="ts">
  // Pole data ve formulářích událostí. Datum se píše rukou (okolo, před, mezi …, jako
  // v Ancestry 1); tlačítko vedle otevře kalendář pro přesné datum.
  import DatePicker from "./DatePicker.svelte";
  import { tx } from "./texts";

  let {
    value = $bindable(""),
    placeholder = "",
    bad = false,
  }: {
    value?: string;
    placeholder?: string;
    /** Datum nedává smysl (kontrola rodokmenu ho zvýrazní). */
    bad?: boolean;
  } = $props();

  let open = $state(false);
  let input: HTMLInputElement;
</script>

<span class="datefield">
  <input class="date" class:bad {placeholder} bind:value bind:this={input} />
  <button
    type="button"
    class="date-pick"
    tabindex="-1"
    title={tx().pick}
    aria-label={tx().pick}
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <rect x="1.5" y="2.5" width="13" height="12" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.3" />
      <path d="M1.5 6h13M5 1v3M11 1v3" stroke="currentColor" stroke-width="1.3" />
      <rect x="4" y="8.5" width="2" height="2" fill="currentColor" />
    </svg>
  </button>
  {#if open}
    <DatePicker
      {value}
      onpick={(text) => {
        value = text;
        open = false;
        input.focus();
      }}
      onclose={() => (open = false)}
    />
  {/if}
</span>

<style>
  .datefield { position: relative; display: flex; align-items: center; flex: 1; min-width: 0; }
  .datefield input { flex: 1; min-width: 0; width: 100%; }
  .bad { border-color: #d4a72c !important; }
  .date-pick {
    flex: none;
    border: none;
    background: transparent;
    color: var(--muted);
    padding: 0.2rem 0.3rem;
    margin-left: 0.1rem;
    display: inline-flex;
    align-items: center;
  }
  .date-pick:hover { color: var(--accent); }
</style>
