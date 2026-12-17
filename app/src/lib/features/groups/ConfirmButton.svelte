<script lang="ts">
  // Tlačítko s potvrzením přímo na místě (bez systémového dotazu): první klik se zeptá.
  let {
    label,
    question,
    yes = "Ano",
    disabled = false,
    onconfirm,
  }: { label: string; question: string; yes?: string; disabled?: boolean; onconfirm: () => void } = $props();
  let asking = $state(false);
</script>

{#if asking}
  <span class="ask">
    {question}
    <button class="danger" onclick={() => ((asking = false), onconfirm())}>{yes}</button>
    <button onclick={() => (asking = false)}>Ne</button>
  </span>
{:else}
  <button {disabled} onclick={() => (asking = true)}>{label}</button>
{/if}

<style>
  .ask { display: inline-flex; gap: 0.3rem; align-items: center; font-size: 0.9rem; }
  .danger { background: #c0392b; color: #fff; border-color: #c0392b; }
</style>
