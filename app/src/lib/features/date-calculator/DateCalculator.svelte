<script lang="ts">
  import { locale, t } from "$lib/i18n";
  import { tx } from "./texts";
  // Kalkulačka dat: rozdíl mezi dvěma daty, datum plus nebo minus doba, den v týdnu.
  import { invoke } from "@tauri-apps/api/core";
  import Modal from "$lib/Modal.svelte";
  import type { FeatureProps } from "../types";
  import { errorText, today } from "../anniversaries/calendar";

  interface DateInfo {
    text: string;
    long: string;
    weekday: string;
    zodiac: string;
    day_of_year: number;
    leap_year: boolean;
    before_gregorian: boolean;
  }
  interface DateDifference {
    days: number;
    years: number;
    months: number;
    rest_days: number;
    weeks: number;
    week_days: number;
    negative: boolean;
    text: string;
  }

  let { onclose }: FeatureProps = $props();

  const now = today();
  const todayText = t().dates.numeric(now.day, now.month, now.year);
  let from = $state(localStorage.getItem("dateCalc.from") ?? todayText);
  let to = $state(todayText);
  let years = $state<number | null>(null);
  let months = $state<number | null>(null);
  let days = $state<number | null>(null);
  let sign = $state<1 | -1>(1);

  let fromInfo = $state<DateInfo | string | null>(null);
  let toInfo = $state<DateInfo | string | null>(null);
  let diff = $state<DateDifference | null>(null);
  let added = $state<DateInfo | string | null>(null);

  async function info(text: string): Promise<DateInfo | string | null> {
    if (!text.trim()) return null;
    try {
      return await invoke<DateInfo>("date_info", { date: text });
    } catch (e) {
      return errorText(e);
    }
  }

  $effect(() => {
    const a = from;
    const b = to;
    localStorage.setItem("dateCalc.from", a);
    info(a).then((i) => (fromInfo = i));
    info(b).then((i) => (toInfo = i));
    invoke<DateDifference>("date_difference", { from: a, to: b })
      .then((d) => (diff = d))
      .catch(() => (diff = null));
  });

  $effect(() => {
    const a = from;
    const s = sign;
    // prázdné pole je null, desetinné číslo jádro nepřijme
    const [y, m, d] = [years, months, days].map((v) => Math.trunc(Number(v) || 0));
    invoke<DateInfo>("date_add", { date: a, years: s * y, months: s * m, days: s * d })
      .then((i) => (added = i))
      .catch((e) => (added = a.trim() ? errorText(e) : null));
  });

  function plural(n: number, word: (n: number) => string) {
    return `${n.toLocaleString(locale())} ${word(n)}`;
  }

  /** Doba z rozdílu přenese do přičítání (např. pro kontrolu). */
  function useDifference() {
    if (!diff) return;
    years = diff.years;
    months = diff.months;
    days = diff.rest_days;
    sign = diff.negative ? -1 : 1;
  }
</script>

{#snippet described(i: DateInfo | string | null)}
  {#if typeof i === "string"}<span class="error">{i}</span>
  {:else if i}<span class="muted">{i.weekday}, {tx().dayOfYear(i.day_of_year)}{i.leap_year ? tx().leapYear : ""}, {tx().zodiac(i.zodiac)}</span>{/if}
{/snippet}

<Modal title={tx().title} {onclose}>
  <section>
    <h3>{tx().differenceTitle}</h3>
    <div class="grid">
      <label for="dc-from">{tx().from}</label>
      <div><input id="dc-from" bind:value={from} placeholder={tx().datePlaceholder} /> <button class="small" onclick={() => (from = todayText)}>{tx().today}</button><br />{@render described(fromInfo)}</div>
      <label for="dc-to">{tx().to}</label>
      <div><input id="dc-to" bind:value={to} placeholder={tx().datePlaceholder} /> <button class="small" onclick={() => (to = todayText)}>{tx().today}</button><br />{@render described(toInfo)}</div>
    </div>
    {#if diff}
      <p class="result" data-testid="difference">
        <strong>{diff.text}</strong>{diff.negative ? tx().earlier : ""}<br />
        <span class="muted">
          {tx().total(plural(diff.days, tx().days), plural(diff.weeks, tx().weeks), diff.week_days ? plural(diff.week_days, tx().days) : null)}
        </span>
        <button class="link" onclick={useDifference}>{tx().useBelow}</button>
      </p>
    {/if}
  </section>
  <section>
    <h3>{tx().addTitle}</h3>
    <div class="span">
      <span>{from || "…"}</span>
      <select bind:value={sign} aria-label={tx().sign}>
        <option value={1}>+</option>
        <option value={-1}>−</option>
      </select>
      <label><input type="number" bind:value={years} min="0" placeholder="0" aria-label={tx().years} /> {tx().yearsUnit}</label>
      <label><input type="number" bind:value={months} min="0" placeholder="0" aria-label={tx().months} /> {tx().monthsUnit}</label>
      <label><input type="number" bind:value={days} min="0" placeholder="0" aria-label={tx().daysLabel} /> {tx().daysUnit}</label>
    </div>
    {#if typeof added === "string"}
      <p class="error">{added}</p>
    {:else if added}
      <p class="result" data-testid="added"><strong>{added.text}</strong> <span class="muted">({added.weekday}, {added.long})</span></p>
    {/if}
  </section>
  {#if (typeof fromInfo === "object" && fromInfo?.before_gregorian) || (typeof toInfo === "object" && toInfo?.before_gregorian)}
    <p class="muted small">
      {tx().gregorian}
    </p>
  {/if}
  {#snippet footer()}
    <button class="primary" onclick={onclose}>{t().common.close}</button>
  {/snippet}
</Modal>

<style>
  h3 { margin: 0 0 0.5rem; font-size: 0.95rem; }
  section { margin-bottom: 1rem; }
  .grid { display: grid; grid-template-columns: 2.5rem 1fr; gap: 0.4rem 0.5rem; align-items: baseline; }
  .grid input { width: 9rem; }
  .span { display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; }
  .span input { width: 4.5rem; }
  .result { margin: 0.5rem 0 0; }
  .muted { color: var(--muted); font-size: 0.85rem; }
  .small { font-size: 0.8rem; padding: 0.1rem 0.4rem; }
  .error { color: var(--danger); font-size: 0.85rem; }
  .link { border: none; background: transparent; text-decoration: underline; color: var(--accent); font-size: 0.85rem; }
</style>
