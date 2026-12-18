<script lang="ts">
  import { t } from "$lib/i18n";
  // Tlačítko s potvrzením přímo na místě (bez systémového dotazu): první klik se zeptá.
  let {
    label,
    question,
    yes,
    disabled = false,
    onconfirm,
  }: { label: string; question: string; yes?: string; disabled?: boolean; onconfirm: () => void } = $props();
  let asking = $state(false);
</script>

{#if asking}
  <span class="ask">
    {question}
    <button class="danger" onclick={() => ((asking = false), onconfirm())}>{yes ?? t().common.yes}</button>
    <button onclick={() => (asking = false)}>{t().common.no}</button>
  </span>
{:else}
  <button {disabled} onclick={() => (asking = true)}>{label}</button>
{/if}

<style>
  .ask { display: inline-flex; gap: 0.3rem; align-items: center; font-size: 0.9rem; }
  .danger { background: var(--danger); color: #fff; border-color: var(--danger); }
</style>
