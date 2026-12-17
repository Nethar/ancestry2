// Přetažení osoby ze seznamu (např. do uloženého zobrazení). Vlastní tažení
// myší místo HTML drag & drop, které ve webview na Windows koliduje
// s přetahováním souborů. Po puštění dostane prvek pod myší událost
// „persondrop“ s číslem osoby a místem puštění.

export interface PersonDropDetail {
  id: number;
  clientX: number;
  clientY: number;
}

declare global {
  interface HTMLElementEventMap {
    persondrop: CustomEvent<PersonDropDetail>;
  }
  interface SVGElementEventMap {
    persondrop: CustomEvent<PersonDropDetail>;
  }
}

/** Akce Svelte: `use:personDrag={id}` na položce seznamu osob. */
export function personDrag(node: HTMLElement, id: number) {
  let current = id;
  let start: { x: number; y: number; pointer: number } | null = null;
  let ghost: HTMLElement | null = null;

  function down(e: PointerEvent) {
    if (e.button !== 0) return;
    start = { x: e.clientX, y: e.clientY, pointer: e.pointerId };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", cancel);
  }

  function move(e: PointerEvent) {
    if (!start || e.pointerId !== start.pointer) return;
    if (!ghost) {
      if (Math.hypot(e.clientX - start.x, e.clientY - start.y) < 6) return;
      ghost = document.createElement("div");
      ghost.className = "person-drag-ghost";
      ghost.textContent = (node.querySelector(".name")?.textContent ?? node.textContent ?? "").trim();
      Object.assign(ghost.style, {
        position: "fixed",
        zIndex: "100",
        pointerEvents: "none",
        padding: "0.3rem 0.6rem",
        borderRadius: "0.4rem",
        background: "var(--panel, #fff)",
        border: "1px solid var(--accent, #2f6fde)",
        boxShadow: "0 0.3rem 0.8rem rgb(0 0 0 / 0.2)",
        font: "inherit",
        fontSize: "0.9rem",
        whiteSpace: "nowrap",
      });
      document.body.appendChild(ghost);
      document.body.classList.add("person-dragging");
      document.body.style.userSelect = "none";
    }
    ghost.style.left = `${e.clientX + 12}px`;
    ghost.style.top = `${e.clientY + 8}px`;
  }

  function up(e: PointerEvent) {
    const dragged = !!ghost;
    cleanup();
    if (!dragged) return;
    // klik, který po tažení může následovat, nemá osobu vybrat
    suppressUntil = Date.now() + 400;
    const target = document.elementFromPoint(e.clientX, e.clientY);
    target?.dispatchEvent(
      new CustomEvent<PersonDropDetail>("persondrop", {
        bubbles: true,
        detail: { id: current, clientX: e.clientX, clientY: e.clientY },
      }),
    );
  }
  let suppressUntil = 0;
  function click(e: MouseEvent) {
    if (Date.now() < suppressUntil) {
      e.stopImmediatePropagation();
      e.preventDefault();
    }
  }

  function cancel() {
    cleanup();
  }

  function cleanup() {
    start = null;
    ghost?.remove();
    ghost = null;
    document.body.classList.remove("person-dragging");
    document.body.style.userSelect = "";
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", up);
    window.removeEventListener("pointercancel", cancel);
  }

  node.addEventListener("pointerdown", down);
  node.addEventListener("click", click, true);
  return {
    update(next: number) {
      current = next;
    },
    destroy() {
      cleanup();
      node.removeEventListener("pointerdown", down);
      node.removeEventListener("click", click, true);
    },
  };
}
