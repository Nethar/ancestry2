// @ts-nocheck – běží v prohlížeči příbuzného jako samostatný skript, ne v programu
// Skript stránky dotazníku (vkládá se do souboru HTML jako text, běží v prohlížeči
// příbuzného bez internetu). Údaje: #q-data (osoby), #q-texts (texty), #q-meta (od koho).
// Vše se vypisuje přes textContent/value, nikdy jako HTML.
(function () {
  "use strict";
  const read = (id) => JSON.parse(document.getElementById(id).textContent);
  const Q = read("q-data");
  const T = read("q-texts");
  const META = read("q-meta");
  const FIELDS = ["given", "surname", "birth_surname", "birth_date", "birth_place", "death_date", "death_place", "occupation"];
  const STORE = "atavia-dotaznik-" + Q.token;
  const fill = (s, vars) => s.replace(/\{(\w+)\}/g, (_, k) => (vars[k] ?? ""));

  // ── stav (rozepsané odpovědi se ukládají v prohlížeči) ──
  let state = { persons: {}, unions: {}, added: [], respondent: "", note: "", next: 1 };
  try {
    const saved = JSON.parse(localStorage.getItem(STORE) || "null");
    if (saved && typeof saved === "object") state = Object.assign(state, saved);
  } catch (e) {
    /* soukromé okno nebo zakázané úložiště: dotazník funguje i bez konceptu */
  }
  const persist = () => {
    try {
      localStorage.setItem(STORE, JSON.stringify(state));
    } catch (e) {
      /* viz výše */
    }
    updateCount();
  };

  const byId = new Map(Q.persons.map((p) => [p.id, p]));
  const personState = (id) => (state.persons[id] ||= { values: {}, note: "" });
  const value = (p, f) => {
    const s = state.persons[p.id];
    return s && f in s.values ? s.values[f] : p[f] || "";
  };

  // ── pomůcky pro stavbu stránky ──
  function h(tag, attrs, ...children) {
    const el = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs || {})) {
      if (k === "class") el.className = v;
      else if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
      else if (v !== undefined && v !== null && v !== false) el.setAttribute(k, v === true ? "" : v);
    }
    for (const c of children.flat()) if (c !== null && c !== undefined && c !== false) el.append(c);
    return el;
  }
  function input(label, val, original, onchange, opts) {
    opts = opts || {};
    const field = h(opts.multiline ? "textarea" : "input", {
      placeholder: opts.hint || "",
      rows: opts.multiline ? 3 : undefined,
      "aria-label": opts.aria || label,
    });
    field.value = val;
    const mark = () => field.classList.toggle("changed", original !== undefined && field.value.trim() !== (original || "").trim());
    mark();
    field.addEventListener("input", () => {
      onchange(field.value);
      mark();
    });
    return h("label", { class: opts.wide ? "wide" : "" }, h("span", {}, label), field);
  }
  const names = (list) => list.filter(Boolean).join(", ");

  // ── osoba z rodokmenu ──
  function personCard(p) {
    const s = personState(p.id);
    const set = (f) => (v) => {
      s.values[f] = v;
      persist();
    };
    const span = [p.birth_date && "* " + p.birth_date, p.death_date && "† " + p.death_date].filter(Boolean).join("  ");
    const rel = [];
    const parents = [p.father_name, p.mother_name].filter(Boolean);
    if (parents.length) rel.push(T.parents + ": " + parents.join(" " + T.and + " "));
    const partners = p.unions.map((u) => u.partner_name).filter(Boolean);
    if (partners.length) rel.push(T.partners + ": " + names(partners));
    if (p.children.length) rel.push(T.children + ": " + names(p.children.map((c) => c[1])));
    const showMaiden = p.sex !== "M";
    const card = h(
      "article",
      { class: "person", "data-id": String(p.id) },
      h("h2", {}, p.name || T.unnamed, span ? h("small", {}, span) : null),
      rel.length ? h("p", { class: "rel" }, rel.join(" · ")) : null,
      h(
        "div",
        { class: "grid" },
        input(T.given, value(p, "given"), p.given, set("given")),
        input(T.surname, value(p, "surname"), p.surname, set("surname")),
        showMaiden ? input(T.birthSurname, value(p, "birth_surname"), p.birth_surname, set("birth_surname"), { hint: T.birthSurnameHint }) : null,
        input(T.occupation, value(p, "occupation"), p.occupation, set("occupation")),
        input(T.birth + " – " + T.date, value(p, "birth_date"), p.birth_date, set("birth_date"), { hint: "12. 3. 1920" }),
        input(T.birth + " – " + T.place, value(p, "birth_place"), p.birth_place, set("birth_place")),
        input(T.death + " – " + T.date, value(p, "death_date"), p.death_date, set("death_date"), { hint: p.living ? T.deathHint : "" }),
        input(T.death + " – " + T.place, value(p, "death_place"), p.death_place, set("death_place")),
      ),
      p.unions
        .filter((u) => u.partner === null || !shownBefore(p, u.partner))
        .map((u) => unionFields(p, u)),
      input(T.memories, s.note, "", (v) => {
        s.note = v;
        persist();
      }, { multiline: true, hint: T.memoriesHint, wide: true }),
      addButtons(p.id, p.name, p.unions, !(p.father && p.mother)),
      h("div", { class: "added", "data-of": String(p.id) }),
    );
    return card;
  }
  // Sňatek se vyplňuje jen u první z dvojice osob v dotazníku.
  function shownBefore(p, partner) {
    const i = Q.persons.findIndex((x) => x.id === partner);
    return i >= 0 && i < Q.persons.indexOf(p);
  }
  function unionFields(p, u) {
    const s = (state.unions[u.family] ||= { values: {}, person: p.id, partner_name: u.partner_name });
    const get = (f) => (f in s.values ? s.values[f] : u[f] || "");
    const set = (f) => (v) => {
      s.values[f] = v;
      persist();
    };
    return h(
      "fieldset",
      { class: "union" },
      h("legend", {}, fill(T.marriage, { name: u.partner_name || "?" })),
      h(
        "div",
        { class: "grid" },
        input(T.date, get("marriage_date"), u.marriage_date, set("marriage_date"), { hint: "1948" }),
        input(T.place, get("marriage_place"), u.marriage_place, set("marriage_place")),
      ),
    );
  }
  function addButtons(of, name, unions, canAddParent) {
    const add = (relation) => () => {
      const key = "n" + state.next++;
      const family = relation === "child" && unions && unions.length === 1 ? unions[0].family : null;
      state.added.push({ key, relation, of, family, sex: "U", values: {}, note: "" });
      persist();
      render();
      const el = document.querySelector('[data-key="' + key + '"] input');
      if (el) el.focus();
    };
    return h(
      "div",
      { class: "buttons" },
      h("button", { type: "button", onclick: add("child") }, T.addChild),
      canAddParent ? h("button", { type: "button", onclick: add("parent") }, T.addParent) : null,
      h("button", { type: "button", onclick: add("partner") }, T.addPartner),
    );
  }

  // ── nová osoba ──
  function anchorName(of) {
    if (typeof of === "number") return byId.get(of)?.name || "?";
    const n = state.added.find((a) => a.key === of);
    return n ? newName(n) : "?";
  }
  function newName(n) {
    return ((n.values.given || "") + " " + (n.values.surname || "")).trim() || T.unnamed;
  }
  function newCard(n) {
    const set = (f) => (v) => {
      n.values[f] = v;
      persist();
      if (f === "given" || f === "surname") renameNew(n);
    };
    const title = { child: T.newChild, parent: T.newParent, partner: T.newPartner }[n.relation];
    const anchor = typeof n.of === "number" ? byId.get(n.of) : null;
    const unions = anchor ? anchor.unions.filter((u) => u.partner !== null) : [];
    const familyPick =
      n.relation === "child" && unions.length > 0
        ? h(
            "label",
            {},
            h("span", {}, T.withPartner),
            (() => {
              const sel = h(
                "select",
                {
                  onchange: (e) => {
                    n.family = e.target.value ? Number(e.target.value) : null;
                    persist();
                  },
                },
                unions.map((u) => h("option", { value: String(u.family) }, u.partner_name)),
                h("option", { value: "" }, T.unknownPartner),
              );
              sel.value = n.family === null || n.family === undefined ? "" : String(n.family);
              return sel;
            })(),
          )
        : null;
    const sex = h(
      "select",
      {
        "aria-label": T.sex,
        onchange: (e) => {
          n.sex = e.target.value;
          persist();
          render();
        },
      },
      h("option", { value: "U" }, "–"),
      h("option", { value: "M" }, T.male),
      h("option", { value: "F" }, T.female),
    );
    sex.value = n.sex;
    const v = (f) => n.values[f] || "";
    return h(
      "article",
      { class: "person new", "data-key": n.key },
      h("h3", {}, fill(title, { name: anchorName(n.of) })),
      h(
        "div",
        { class: "grid" },
        input(T.given, v("given"), undefined, set("given")),
        input(T.surname, v("surname"), undefined, set("surname")),
        h("label", {}, h("span", {}, T.sex), sex),
        n.sex !== "M" ? input(T.birthSurname, v("birth_surname"), undefined, set("birth_surname"), { hint: T.birthSurnameHint }) : null,
        familyPick,
        input(T.occupation, v("occupation"), undefined, set("occupation")),
        input(T.birth + " – " + T.date, v("birth_date"), undefined, set("birth_date"), { hint: "12. 3. 1920" }),
        input(T.birth + " – " + T.place, v("birth_place"), undefined, set("birth_place")),
        input(T.death + " – " + T.date, v("death_date"), undefined, set("death_date"), { hint: T.deathHint }),
        input(T.death + " – " + T.place, v("death_place"), undefined, set("death_place")),
      ),
      input(T.memories, n.note || "", undefined, (val) => {
        n.note = val;
        persist();
      }, { multiline: true, hint: T.memoriesHint, wide: true }),
      h(
        "div",
        { class: "buttons" },
        h("button", { type: "button", onclick: addNewTo(n, "child") }, T.addChild),
        h("button", { type: "button", onclick: addNewTo(n, "partner") }, T.addPartner),
        h(
          "button",
          {
            type: "button",
            class: "remove",
            onclick: () => {
              // s osobou zmizí i ti, které k ní příbuzný přidal
              const drop = new Set([n.key]);
              let grew = true;
              while (grew) {
                grew = false;
                for (const a of state.added)
                  if (!drop.has(a.key) && drop.has(a.of)) {
                    drop.add(a.key);
                    grew = true;
                  }
              }
              state.added = state.added.filter((a) => !drop.has(a.key));
              persist();
              render();
            },
          },
          T.remove,
        ),
      ),
      h("div", { class: "added", "data-of": n.key }),
    );
  }
  const addNewTo = (n, relation) => () => {
    const key = "n" + state.next++;
    state.added.push({ key, relation, of: n.key, family: null, sex: "U", values: {}, note: "" });
    persist();
    render();
  };
  function renameNew(n) {
    for (const a of state.added)
      if (a.of === n.key) {
        const el = document.querySelector('[data-key="' + a.key + '"] h3');
        const title = { child: T.newChild, parent: T.newParent, partner: T.newPartner }[a.relation];
        if (el) el.textContent = fill(title, { name: newName(n) });
      }
  }

  // ── odpovědi ──
  function collect() {
    const persons = [];
    for (const p of Q.persons) {
      const s = state.persons[p.id];
      if (!s) continue;
      const changes = {};
      for (const f of FIELDS)
        if (f in s.values && s.values[f].trim() !== (p[f] || "").trim()) changes[f] = { was: p[f] || "", new: s.values[f].trim() };
      if (Object.keys(changes).length || s.note.trim()) persons.push({ id: p.id, name: p.name, changes, note: s.note.trim() });
    }
    const unions = [];
    for (const p of Q.persons)
      for (const u of p.unions) {
        const s = state.unions[u.family];
        if (!s || s.person !== p.id) continue;
        const changes = {};
        for (const f of ["marriage_date", "marriage_place"])
          if (f in s.values && s.values[f].trim() !== (u[f] || "").trim()) changes[f] = { was: u[f] || "", new: s.values[f].trim() };
        if (Object.keys(changes).length) unions.push({ family: u.family, person: p.id, partner_name: u.partner_name, changes });
      }
    const added = state.added
      .filter((n) => Object.values(n.values).some((v) => v.trim()) || (n.note || "").trim())
      .map((n) => {
        const o = { key: n.key, relation: n.relation, of: n.of, family: n.family ?? null, sex: n.sex, note: (n.note || "").trim() };
        for (const f of FIELDS) o[f] = (n.values[f] || "").trim();
        return o;
      });
    return {
      format: "atavia-dotaznik",
      v: 1,
      token: Q.token,
      tree: Q.tree_name,
      respondent: state.respondent.trim(),
      persons,
      unions,
      added,
      note: state.note.trim(),
    };
  }
  function countChanges(a) {
    let n = a.added.length + (a.note ? 1 : 0);
    for (const p of a.persons) n += Object.keys(p.changes).length + (p.note ? 1 : 0);
    for (const u of a.unions) n += Object.keys(u.changes).length;
    return n;
  }
  function base64(text) {
    const bytes = new TextEncoder().encode(text);
    let bin = "";
    for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode.apply(null, bytes.subarray(i, i + 0x8000));
    return btoa(bin);
  }
  // Text odpovědí: čitelné shrnutí a pod ním blok pro program.
  function answerText() {
    const a = collect();
    const L = (f) => T.fieldLabels[f] || f;
    const lines = [fill(T.summaryHead, { tree: Q.tree_name, name: a.respondent }).replace(/ +/g, " "), ""];
    for (const p of a.persons) {
      lines.push(p.name + ":");
      for (const [f, c] of Object.entries(p.changes)) lines.push("  " + L(f) + ": " + (c.was || "–") + " → " + (c.new || "–"));
      if (p.note) lines.push("  " + T.memories + ": " + p.note.replace(/\s*\n\s*/g, " / "));
    }
    for (const u of a.unions) {
      lines.push((byId.get(u.person)?.name || "") + " + " + u.partner_name + ":");
      for (const [f, c] of Object.entries(u.changes)) lines.push("  " + L(f) + ": " + (c.was || "–") + " → " + (c.new || "–"));
    }
    for (const n of a.added) {
      const title = { child: T.newChild, parent: T.newParent, partner: T.newPartner }[n.relation];
      const name = (n.given + " " + n.surname).trim() || T.unnamed;
      const dates = [n.birth_date || n.birth_place ? "* " + (n.birth_date + " " + n.birth_place).trim() : "", n.death_date || n.death_place ? "† " + (n.death_date + " " + n.death_place).trim() : ""].filter(Boolean);
      lines.push(fill(title, { name: anchorName(n.of) }) + ": " + [name].concat(dates, n.occupation ? [n.occupation] : []).join(", "));
      if (n.note) lines.push("  " + T.memories + ": " + n.note.replace(/\s*\n\s*/g, " / "));
    }
    if (a.note) lines.push("", a.note);
    const b64 = base64(JSON.stringify(a)).match(/.{1,76}/g) || [];
    lines.push("", T.summaryKeep, "-----BEGIN ATAVIA-----", ...b64, "-----END ATAVIA-----", "");
    return { text: lines.join("\n"), count: countChanges(a), answers: a };
  }

  // ── stránka ──
  const main = document.getElementById("persons");
  function render() {
    main.replaceChildren(...Q.persons.map(personCard));
    // nové osoby pod osobou, ke které patří (i řetězově)
    const placed = new Set();
    let progress = true;
    while (progress) {
      progress = false;
      for (const n of state.added) {
        if (placed.has(n.key)) continue;
        const box = document.querySelector('.added[data-of="' + n.of + '"]');
        if (box) {
          box.append(newCard(n));
          placed.add(n.key);
          progress = true;
        }
      }
    }
    updateCount();
  }
  const status = document.getElementById("status");
  const out = document.getElementById("out");
  function updateCount() {
    const { count } = answerText();
    document.getElementById("count").textContent = count ? fill(T.changesCount, { n: count }) : T.noChanges;
    out.value = "";
    out.parentElement.hidden = true;
  }
  function ready() {
    if (!state.respondent.trim()) {
      status.textContent = T.needName;
      status.className = "status warn";
      document.getElementById("respondent").focus();
      return null;
    }
    return answerText();
  }
  function showText(text) {
    out.value = text;
    out.parentElement.hidden = false;
  }
  async function copy() {
    status.textContent = "";
    const r = ready();
    if (!r) return false;
    showText(r.text);
    try {
      await navigator.clipboard.writeText(r.text);
      status.textContent = T.copied;
      status.className = "status ok";
      return true;
    } catch (e) {
      out.focus();
      out.select();
      let ok = false;
      try {
        ok = document.execCommand("copy");
      } catch (e2) {
        ok = false;
      }
      status.textContent = ok ? T.copied : T.copyFailed;
      status.className = ok ? "status ok" : "status warn";
      return ok;
    }
  }

  document.getElementById("respondent").value = state.respondent;
  document.getElementById("respondent").addEventListener("input", (e) => {
    state.respondent = e.target.value;
    persist();
  });
  document.getElementById("note").value = state.note;
  document.getElementById("note").addEventListener("input", (e) => {
    state.note = e.target.value;
    persist();
  });
  document.getElementById("copy").addEventListener("click", copy);
  const mailBtn = document.getElementById("mail");
  if (mailBtn)
    mailBtn.addEventListener("click", async () => {
      const r = ready();
      if (!r) return;
      await copy();
      // krátké odpovědi rovnou do těla e-mailu, dlouhé by odkaz nepřenesl
      const body = r.text.length < 1500 ? r.text : T.mailBodyPaste;
      location.href = "mailto:" + encodeURIComponent(META.email).replace(/%40/g, "@") + "?subject=" + encodeURIComponent(T.mailSubject) + "&body=" + encodeURIComponent(body);
    });
  document.getElementById("file").addEventListener("click", () => {
    const r = ready();
    if (!r) return;
    showText(r.text);
    const url = URL.createObjectURL(new Blob([r.text], { type: "text/plain;charset=utf-8" }));
    const a = h("a", { href: url, download: T.fileName });
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 10000);
  });
  render();
})();
