// Stránka statistik stažení: čte stats.json z větve „download-stats“
// (zapisuje ho .github/workflows/download-stats.yml) a kreslí grafy.
(async function () {
  const SOURCE = "https://raw.githubusercontent.com/nethar/atavia/download-stats/stats.json";
  // pro zkoušku lze podstrčit místní soubor: statistiky.html?data=stats.json
  const local = new URLSearchParams(location.search).get("data");
  const url = local && /^[\w./-]+$/.test(local) ? local : SOURCE;
  const meta = document.getElementById("meta");

  let stats;
  try {
    const res = await fetch(url, { cache: "no-store" });
    if (!res.ok) throw new Error(res.status);
    stats = await res.json();
  } catch {
    meta.textContent = "Data zatím nejsou k dispozici. Sběr začne prvním během automatu.";
    return;
  }

  const NS = "http://www.w3.org/2000/svg";
  const num = (n) => n.toLocaleString("cs-CZ");
  const dateFmt = new Intl.DateTimeFormat("cs-CZ", { day: "numeric", month: "numeric", year: "numeric", timeZone: "Europe/Prague" });
  const timeFmt = new Intl.DateTimeFormat("cs-CZ", { day: "numeric", month: "numeric", hour: "2-digit", minute: "2-digit", timeZone: "Europe/Prague" });
  const dayLabel = (d) => dateFmt.format(new Date(`${d}T12:00:00Z`));
  const dayKey = (date) => date.toLocaleDateString("sv-SE", { timeZone: "Europe/Prague" });
  const DAY = 86400000;

  function el(name, attrs = {}, parent) {
    const node = document.createElementNS(NS, name);
    for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
    if (parent) parent.append(node);
    return node;
  }
  function text(parent, x, y, content, attrs = {}) {
    const t = el("text", { x, y, ...attrs }, parent);
    t.textContent = content;
    return t;
  }
  function html(tag, content, parent, attrs = {}) {
    const node = document.createElement(tag);
    if (content !== undefined) node.textContent = content;
    Object.assign(node, attrs);
    if (parent) parent.append(node);
    return node;
  }
  /** „Hezké“ maximum osy a krok mřížky. */
  function niceScale(max) {
    if (max <= 4) return { max: 4, step: 1 };
    const raw = max / 4;
    const mag = 10 ** Math.floor(Math.log10(raw));
    const step = [1, 2, 2.5, 5, 10].map((m) => m * mag).find((s) => s >= raw);
    return { max: Math.ceil(max / step) * step, step };
  }
  /** Bublina s popisem; lines = [[text, barva?], …]. */
  function tooltip(box) {
    const tip = html("div", undefined, box, { className: "tip" });
    return {
      show(evt, lines) {
        tip.replaceChildren();
        lines.forEach(([t, color], i) => {
          const row = html("div", undefined, tip);
          if (color) html("i", undefined, row).style.cssText = `display:inline-block;width:.6rem;height:.6rem;border-radius:2px;margin-right:.35rem;background:${color}`;
          html(i ? "span" : "b", t, row);
        });
        tip.style.display = "block";
        const r = box.getBoundingClientRect();
        let x = evt.clientX - r.left + 14;
        if (x + tip.offsetWidth > r.width) x = evt.clientX - r.left - tip.offsetWidth - 14;
        tip.style.left = `${Math.max(0, x)}px`;
        tip.style.top = `${Math.max(0, evt.clientY - r.top - tip.offsetHeight - 10)}px`;
      },
      hide() {
        tip.style.display = "none";
      },
    };
  }

  const versions = stats.versions;
  const newest = [...versions].reverse();
  const start = stats.start ? new Date(stats.start) : new Date();

  // --- záhlaví a dlaždice ---
  meta.textContent = `Sběr od ${dateFmt.format(start)}, poslední souhrn ${timeFmt.format(new Date(stats.updated))}.`;
  const since = (days) => dayKey(new Date(Date.now() - days * DAY));
  const sumDays = (obj, days) => Object.entries(obj).filter(([d]) => d > since(days)).reduce((s, [, n]) => s + n, 0);
  const downloadsByDay = {};
  for (const v of versions) for (const [d, n] of Object.entries(v.daily)) downloadsByDay[d] = (downloadsByDay[d] ?? 0) + n;
  const tiles = document.getElementById("tiles");
  const tile = (value, label) => {
    const t = html("div", undefined, tiles, { className: "tile" });
    html("b", value, t);
    html("span", label, t);
  };
  if (newest[0]) tile(num(newest[0].total), `stažení nejnovější verze ${newest[0].version}`);
  tile(num(sumDays(downloadsByDay, 7)), "stažení za posledních 7 dní");
  tile(num(Math.round(sumDays(stats.checks, 7) / 7)), "spuštění programu denně (průměr 7 dní)");

  // --- sloupcový graf po dnech ---
  function dayRange(objects) {
    const days = objects.flatMap((o) => Object.keys(o)).sort();
    const first = days[0] ?? dayKey(start);
    const out = [];
    for (let t = Math.max(Date.parse(`${first}T12:00:00Z`), Date.now() - 89 * DAY); dayKey(new Date(t)) <= dayKey(new Date()); t += DAY)
      out.push(dayKey(new Date(t)));
    return out;
  }
  function barChart(id, days, valueOf, detailOf) {
    const box = document.getElementById(id);
    const W = 900, H = 240, L = 44, R = 8, T = 10, B = 26;
    const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, role: "img" }, box);
    const values = days.map(valueOf);
    const { max, step } = niceScale(Math.max(1, ...values));
    const y = (v) => T + (H - T - B) * (1 - v / max);
    for (let v = 0; v <= max; v += step) {
      el("line", { x1: L, x2: W - R, y1: y(v), y2: y(v), stroke: "var(--grid)" }, svg);
      text(svg, L - 6, y(v) + 4, num(v), { "text-anchor": "end" });
    }
    const slot = (W - L - R) / days.length;
    const bw = Math.max(2, Math.min(28, slot - 2));
    const labelEvery = Math.ceil(days.length / 10);
    const tip = tooltip(box);
    days.forEach((d, i) => {
      const x = L + i * slot + (slot - bw) / 2;
      const v = values[i];
      if (v > 0) {
        const h = Math.max(1, H - B - y(v));
        const r = Math.min(4, bw / 2, h);
        // zaoblený jen horní konec, dole sedí na ose
        el("path", {
          d: `M${x},${H - B} v${-(h - r)} q0,${-r} ${r},${-r} h${bw - 2 * r} q${r},0 ${r},${r} v${h - r} z`,
          fill: "var(--bar)",
        }, svg);
      }
      if (i % labelEvery === 0) text(svg, L + i * slot + slot / 2, H - 8, dayLabel(d).replace(/\s?\d{4}$/, ""), { "text-anchor": "middle" });
      const hit = el("rect", { x: L + i * slot, y: T, width: slot, height: H - T - B, fill: "transparent" }, svg);
      hit.addEventListener("mousemove", (e) => tip.show(e, [[`${dayLabel(d)}: ${num(v)}`], ...detailOf(d)]));
      hit.addEventListener("mouseleave", () => tip.hide());
    });
  }
  const hourly = stats.hourly ?? {}; // starší stats.json hodinové kontroly nemá
  const days = dayRange([downloadsByDay, stats.checks, hourly]);
  barChart("daily", days, (d) => downloadsByDay[d] ?? 0, (d) =>
    newest.filter((v) => v.daily[d]).slice(0, 8).map((v) => [`verze ${v.version}: ${num(v.daily[d])}`]),
  );
  barChart("checks", days, (d) => stats.checks[d] ?? 0, () => []);
  barChart("hourly", days, (d) => hourly[d] ?? 0, () => []);

  // --- křivky přechodu na novou verzi ---
  {
    const box = document.getElementById("uptake");
    const COLORS = ["var(--s1)", "var(--s2)", "var(--s3)"];
    const shown = newest.slice(0, 12).reverse(); // starší dřív, barevné kreslit navrch
    const curves = shown.map((v) => {
      const released = Date.parse(v.released);
      const pts = [[0, 0], ...v.series.map(([t, c]) => [(Date.parse(t) - released) / DAY, c])].filter(([x]) => x >= 0);
      return { v, pts, color: COLORS[newest.indexOf(v)] ?? "var(--older)", recent: newest.indexOf(v) < 3 };
    });
    const maxX = Math.max(7, Math.min(30, Math.ceil(Math.max(0, ...curves.flatMap((c) => c.pts.map(([x]) => x))))));
    const legend = html("div", undefined, box, { className: "legend" });
    for (const c of [...curves].reverse().filter((c) => c.recent)) {
      const item = html("span", undefined, legend);
      html("i", undefined, item).style.background = c.color;
      item.append(`verze ${c.v.version}`);
    }
    if (curves.some((c) => !c.recent)) {
      const item = html("span", undefined, legend);
      html("i", undefined, item).style.background = "var(--older)";
      item.append("starší verze");
    }
    const W = 900, H = 280, L = 44, R = 70, T = 10, B = 30;
    const svg = el("svg", { viewBox: `0 0 ${W} ${H}`, role: "img" }, box);
    const { max, step } = niceScale(Math.max(1, ...curves.flatMap((c) => c.pts.map(([, y]) => y))));
    const x = (d) => L + (W - L - R) * Math.min(d, maxX) / maxX;
    const y = (v) => T + (H - T - B) * (1 - v / max);
    for (let v = 0; v <= max; v += step) {
      el("line", { x1: L, x2: W - R, y1: y(v), y2: y(v), stroke: "var(--grid)" }, svg);
      text(svg, L - 6, y(v) + 4, num(v), { "text-anchor": "end" });
    }
    const xStep = maxX <= 10 ? 1 : maxX <= 20 ? 2 : 5;
    for (let d = 0; d <= maxX; d += xStep) text(svg, x(d), H - 12, `${d}`, { "text-anchor": "middle" });
    text(svg, W - R, H - 12, "dní", { "text-anchor": "start", dx: 8 });
    for (const c of curves) {
      // schodovitě: počet platí až do dalšího zápisu
      let d = "";
      c.pts.forEach(([px, py], i) => {
        d += i ? ` H${x(px)} V${y(py)}` : `M${x(px)},${y(py)}`;
      });
      const age = Math.min(maxX, (Date.now() - Date.parse(c.v.released)) / DAY);
      const lastPt = c.pts.at(-1);
      if (age > lastPt[0]) d += ` H${x(age)}`;
      el("path", { d, fill: "none", stroke: c.color, "stroke-width": c.recent ? 2 : 1.5, "stroke-linejoin": "round" }, svg);
      if (c.recent) {
        el("circle", { cx: x(age), cy: y(lastPt[1]), r: 4, fill: c.color, stroke: "var(--panel)", "stroke-width": 2 }, svg);
        text(svg, x(age) + 8, y(lastPt[1]) + 4, c.v.version, { class: "label" });
      }
    }
    // najetí myší: počty všech zobrazených verzí v daném dni od vydání
    const tip = tooltip(box);
    const guide = el("line", { y1: T, y2: H - B, stroke: "var(--muted)", "stroke-dasharray": "3 3", visibility: "hidden" }, svg);
    const hit = el("rect", { x: L, y: T, width: W - L - R, height: H - T - B, fill: "transparent" }, svg);
    hit.addEventListener("mousemove", (e) => {
      const r = svg.getBoundingClientRect();
      const day = Math.max(0, Math.min(maxX, ((e.clientX - r.left) * (W / r.width) - L) / (W - L - R) * maxX));
      guide.setAttribute("x1", x(day));
      guide.setAttribute("x2", x(day));
      guide.setAttribute("visibility", "visible");
      const rows = [...curves].reverse()
        .filter((c) => (Date.now() - Date.parse(c.v.released)) / DAY >= day)
        .slice(0, 6)
        .map((c) => [`${c.v.version}: ${num(c.pts.filter(([px]) => px <= day).at(-1)?.[1] ?? 0)}`, c.recent ? c.color : null]);
      tip.show(e, [[`${day.toFixed(1).replace(".", ",")} dne od vydání`], ...rows]);
    });
    hit.addEventListener("mouseleave", () => {
      tip.hide();
      guide.setAttribute("visibility", "hidden");
    });
  }

  // --- tabulka verzí ---
  {
    const table = document.getElementById("table");
    const head = html("tr", undefined, html("thead", undefined, table));
    for (const h of ["Verze", "Vydáno", "Celkem", "Windows", "macOS", "z toho aktualizace", "Linux", "Za 1 den", "Za 3 dny", "Za 7 dní", "Nejvíc za den"])
      html("th", h, head);
    const body = html("tbody", undefined, table);
    const within = (v, n) => {
      const released = Date.parse(v.released);
      if (Date.now() - released < n * DAY) return "–";
      const pt = v.series.filter(([t]) => Date.parse(t) - released <= n * DAY).at(-1);
      return num(pt?.[1] ?? 0);
    };
    for (const v of newest) {
      const row = html("tr", undefined, body);
      const best = Object.entries(v.daily).sort((a, b) => b[1] - a[1])[0];
      [
        v.version,
        timeFmt.format(new Date(v.released)),
        num(v.total) + (v.before ? "*" : ""),
        num(v.windows),
        num(v.macos + v.macUpdate),
        num(v.macUpdate),
        num(v.linux),
        within(v, 1),
        within(v, 3),
        within(v, 7),
        best ? `${num(best[1])} (${dayLabel(best[0])})` : "–",
      ].forEach((c) => html("td", c, row));
    }
    if (!versions.length) html("td", "Zatím žádná data.", html("tr", undefined, body), { colSpan: 11 });
  }
})();
