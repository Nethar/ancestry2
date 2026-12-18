<script lang="ts">
  import { t } from "$lib/i18n";
  import { tx } from "./texts";
  // Podpořte Ancestry: dobrovolný příspěvek QR platbou na účet autora a kontakt.
  import { invoke } from "@tauri-apps/api/core";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { onMount } from "svelte";
  import Modal from "$lib/Modal.svelte";
  import type { FeatureProps } from "../types";
  import { markShown } from "./reminder";

  let { onclose }: FeatureProps = $props();

  interface Payment {
    account: string;
    iban: string;
    bic: string | null;
    qrSvg: string;
  }

  // adresa poskládaná až tady, aby ji nesbíraly roboty z kódu na webu
  const email = ["ancestry", "nethar.cz"].join("@");
  const WEB = "https://ancestry.nethar.cz/stazeni.html#testovani";
  /** Nabízené částky v Kč; null = částku zadá dárce v bance. */
  const AMOUNTS: (number | null)[] = [100, 200, 500, 1000, null];

  let amount = $state<number | null>(200);
  let payment = $state<Payment | null>(null);

  // okno se ukázalo: další připomenutí až za tři měsíce
  onMount(() => markShown());

  $effect(() => {
    const a = amount;
    invoke<Payment | null>("support_payment", { amount: a })
      .then((p) => (payment = p))
      .catch(() => (payment = null));
  });

  const qrSrc = $derived(payment ? `data:image/svg+xml;utf8,${encodeURIComponent(payment.qrSvg)}` : "");
</script>

<Modal title={tx().title} {onclose}>
  <div class="support">
    <p><strong>{tx().question}</strong></p>
    <p>{tx().text}</p>
    <p>{tx().costs}</p>
    <p>{tx().gift}</p>
    {#if payment}
      <div class="pay">
        <div class="qr">
          <img src={qrSrc} alt={tx().qrAlt} width="180" height="180" />
          <span class="muted small">{tx().qrHint}</span>
        </div>
        <div class="details">
          <div class="amounts" role="group" aria-label={tx().amount}>
            {#each AMOUNTS as a (a)}
              <button class:active={amount === a} aria-pressed={amount === a} onclick={() => (amount = a)}>
                {a === null ? tx().anyAmount : tx().czk(a)}
              </button>
            {/each}
          </div>
          <dl>
            <dt>{tx().account}</dt><dd class="mono">{payment.account}</dd>
            <dt>IBAN</dt><dd class="mono">{payment.iban}</dd>
            {#if payment.bic}<dt>BIC (SWIFT)</dt><dd class="mono">{payment.bic}</dd>{/if}
            <dt>{tx().message}</dt><dd>Ancestry 2</dd>
          </dl>
        </div>
      </div>
    {/if}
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
  .support { max-width: 36rem; }
  p { margin: 0.5rem 0; }
  .pay {
    display: flex; gap: 1rem; align-items: flex-start; margin: 0.75rem 0; padding: 0.75rem;
    border: 1px solid var(--border); border-radius: var(--radius-lg, 8px); background: var(--panel);
  }
  .qr { display: flex; flex-direction: column; align-items: center; gap: 0.3rem; text-align: center; max-width: 180px; }
  .qr img { background: #fff; border-radius: 4px; }
  .details { flex: 1; min-width: 0; }
  .amounts { display: flex; flex-wrap: wrap; gap: 0.3rem; margin-bottom: 0.6rem; }
  .amounts button.active { background: var(--accent); color: var(--accent-ink); border-color: var(--accent); }
  dl { display: grid; grid-template-columns: auto 1fr; gap: 0.2rem 0.6rem; margin: 0; font-size: 0.9rem; }
  dt { color: var(--muted, inherit); opacity: 0.8; }
  dd { margin: 0; overflow-wrap: anywhere; }
  .mono { font-variant-numeric: tabular-nums; user-select: all; }
</style>
