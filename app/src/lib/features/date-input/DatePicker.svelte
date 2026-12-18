<script lang="ts">
  // Kalendář pod polem data: měsíc po dnech, šipky na měsíce, rok se píše číslem
  // (jakýkoli, i dávný: staré rodokmeny sahají hluboko před rok 1600).
  import { onMount, untrack } from "svelte";
  import { t } from "$lib/i18n";
  import { daysInMonth, firstWeekday, formatDate, guessFromText } from "./calendar";
  import { tx } from "./texts";

  let { value, onpick, onclose }: { value: string; onpick: (text: string) => void; onclose: () => void } = $props();

  const now = new Date();
  // kalendář se otevře na datu z pole (nebo aspoň na jeho roce), jinak na dnešku
  const start = untrack(() => guessFromText(value));
  const startYear = start?.year ?? now.getFullYear();
  let year = $state(startYear);
  let month = $state(start?.month ?? now.getMonth() + 1);
  const selected = start?.day ? { year: start.year, month: start.month, day: start.day } : null;
  let yearText = $state(String(startYear));
  let root: HTMLDivElement;

  const cells = $derived.by(() => {
    const lead = firstWeekday(year, month);
    const days = daysInMonth(year, month);
    return [...Array(lead).fill(null), ...Array.from({ length: days }, (_, i) => i + 1)] as (number | null)[];
  });

  function shift(by: number) {
    let m = month + by;
    let y = year;
    if (m < 1) [m, y] = [12, y - 1];
    if (m > 12) [m, y] = [1, y + 1];
    if (y < 1) return;
    [month, year] = [m, y];
    yearText = String(y);
  }

  function setYear(text: string) {
    yearText = text;
    const y = Number(text);
    if (Number.isInteger(y) && y >= 1 && y <= 9999) year = y;
  }

  function pickToday() {
    onpick(formatDate({ year: now.getFullYear(), month: now.getMonth() + 1, day: now.getDate() }));
  }

  function isSelected(day: number) {
    return selected?.year === year && selected.month === month && selected.day === day;
  }

  function isToday(day: number) {
    return now.getFullYear() === year && now.getMonth() + 1 === month && now.getDate() === day;
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      // zavře jen kalendář, ne celé okno
      e.preventDefault();
      e.stopPropagation();
      onclose();
    }
  }

  onMount(() => {
    const outside = (e: MouseEvent) => {
      // klik do vlastního pole nebo na tlačítko kalendáře řeší pole samo
      if (!(root.parentElement ?? root).contains(e.target as Node)) onclose();
    };
    document.addEventListener("mousedown", outside, true);
    return () => document.removeEventListener("mousedown", outside, true);
  });
</script>

<div class="picker" role="dialog" aria-label={tx().pick} bind:this={root} {onkeydown} tabindex="-1">
  <div class="head">
    <button type="button" class="nav" title={tx().prevMonth} aria-label={tx().prevMonth} onclick={() => shift(-1)}>‹</button>
    <select aria-label={tx().month} bind:value={month}>
      {#each t().dates.months as name, i}<option value={i + 1}>{name}</option>{/each}
    </select>
    <input
      class="year"
      type="text"
      inputmode="numeric"
      aria-label={tx().year}
      value={yearText}
      oninput={(e) => setYear(e.currentTarget.value)}
      onkeydown={(e) => e.key === "Enter" && e.preventDefault()}
    />
    <button type="button" class="nav" title={tx().nextMonth} aria-label={tx().nextMonth} onclick={() => shift(1)}>›</button>
  </div>
  <div class="grid">
    {#each t().dates.weekdays as w}<span class="wd">{w.slice(0, 2)}</span>{/each}
    {#each cells as day, i (i)}
      {#if day}
        <button
          type="button"
          class="day"
          class:selected={isSelected(day)}
          class:today={isToday(day)}
          onclick={() => onpick(formatDate({ year, month, day }))}>{day}</button
        >
      {:else}
        <span></span>
      {/if}
    {/each}
  </div>
  <div class="foot">
    <button type="button" class="link" onclick={pickToday}>{tx().today}</button>
  </div>
</div>

<style>
  .picker {
    position: absolute;
    top: calc(100% + 0.2rem);
    left: 0;
    z-index: 50;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: var(--radius-lg, 8px);
    box-shadow: var(--shadow-sm, 0 4px 16px rgba(0, 0, 0, 0.15));
    padding: 0.5rem;
    width: 15.5rem;
    font-size: 0.85rem;
  }
  .picker:focus { outline: none; }
  .head { display: flex; gap: 0.25rem; align-items: center; margin-bottom: 0.35rem; }
  .head select { flex: 1; min-width: 0; }
  .year { width: 3.6rem; text-align: center; }
  .nav { border: none; background: transparent; font-size: 1.1rem; padding: 0 0.35rem; color: inherit; }
  .grid { display: grid; grid-template-columns: repeat(7, 1fr); gap: 2px; }
  .wd { text-align: center; color: var(--muted); font-size: 0.75rem; padding-bottom: 0.15rem; }
  .day { border: 1px solid transparent; background: transparent; padding: 0.2rem 0; border-radius: 4px; color: inherit; }
  .day:hover { background: var(--hover, rgba(0, 0, 0, 0.06)); }
  .day.today { border-color: var(--border); }
  .day.selected { background: var(--accent); color: #fff; }
  .foot { display: flex; justify-content: flex-end; margin-top: 0.3rem; }
  .link { border: none; background: transparent; color: var(--accent); padding: 0; font-size: 0.85rem; }
</style>
