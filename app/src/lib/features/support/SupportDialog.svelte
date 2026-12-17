<script lang="ts">
  import { t } from "$lib/i18n";
  import { tx } from "./texts";
  // Podpořte Ancestry (jako v Ancestry 1, s aktuálním kontaktem).
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Modal from "$lib/Modal.svelte";
  import type { FeatureProps } from "../types";

  let { onclose }: FeatureProps = $props();

  // adresa poskládaná až tady, aby ji nesbíraly roboty z kódu na webu
  const email = ["ancestry", "nethar.cz"].join("@");
  const WEB = "https://ancestry.nethar.cz/stazeni.html#testovani";
</script>

<Modal title={tx().title} {onclose}>
  <div class="support">
    <p><strong>{tx().question}</strong></p>
    <p>{tx().text}</p>
    <p>{tx().recommend}</p>
    <p>
      {tx().writeTo}
      <button class="link" onclick={() => openUrl(`mailto:${email}?subject=Ancestry%202`)}>{email}</button>{tx().thanks}
    </p>
    <p class="muted small">Martin „Nethar“ Doležal</p>
  </div>
  {#snippet footer()}
    <button onclick={() => openUrl(WEB)}>{tx().feedback}</button>
    <button class="primary" onclick={onclose}>{t().common.close}</button>
  {/snippet}
</Modal>

<style>
  .support { max-width: 32rem; }
  p { margin: 0.5rem 0; }
</style>
