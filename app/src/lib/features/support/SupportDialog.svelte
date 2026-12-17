<script lang="ts">
  // Podpořte Ancestry (jako v Ancestry 1, s aktuálním kontaktem).
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Modal from "$lib/Modal.svelte";
  import type { FeatureProps } from "../types";

  let { onclose }: FeatureProps = $props();

  // adresa poskládaná až tady, aby ji nesbíraly roboty z kódu na webu
  const email = ["ancestry", "nethar.cz"].join("@");
  const WEB = "https://ancestry.nethar.cz/#testovani";
</script>

<Modal title="Podpořte Ancestry" {onclose}>
  <div class="support">
    <p><strong>Líbí se vám program Ancestry? Chtěli byste ho podpořit?</strong></p>
    <p>
      Vývoji programu jsem věnoval spoustu času a šířím ho zdarma. Pokud byste mé úsilí chtěli ocenit
      a vyjádřit tak svoji podporu Ancestry, budu moc rád.
    </p>
    <p>Pomůže i to, když program doporučíte dalším rodopiscům nebo napíšete, co nefunguje a co vám chybí.</p>
    <p>
      Napište prosím na
      <button class="link" onclick={() => openUrl(`mailto:${email}?subject=Ancestry%202`)}>{email}</button>,
      děkuji!
    </p>
    <p class="muted small">Martin „Nethar“ Doležal</p>
  </div>
  {#snippet footer()}
    <button onclick={() => openUrl(WEB)}>Zpětná vazba na webu</button>
    <button class="primary" onclick={onclose}>Zavřít</button>
  {/snippet}
</Modal>

<style>
  .support { max-width: 32rem; }
  p { margin: 0.5rem 0; }
</style>
