// Vlastní texty na klávesách F9–F12 (jako v Ancestry 1): vloží se do pole, ve kterém je kurzor.
const KEY = "snippets";
export const SNIPPET_KEYS = ["F9", "F10", "F11", "F12"] as const;

export function loadSnippets(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return SNIPPET_KEYS.map((_, i) => (typeof v[i] === "string" ? v[i] : ""));
  } catch {
    return ["", "", "", ""];
  }
}

export function saveSnippets(values: string[]) {
  localStorage.setItem(KEY, JSON.stringify(values));
}

/** Obsluha klávesy: vrací true, pokud text vložila. */
export function insertSnippet(e: KeyboardEvent): boolean {
  const i = SNIPPET_KEYS.indexOf(e.key as (typeof SNIPPET_KEYS)[number]);
  if (i < 0 || e.altKey || e.ctrlKey || e.metaKey) return false;
  const el = document.activeElement;
  if (!(el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) || el.readOnly) return false;
  if (el instanceof HTMLInputElement && !["text", "search", ""].includes(el.type)) return false;
  const text = loadSnippets()[i];
  if (!text) return false;
  e.preventDefault();
  el.setRangeText(text, el.selectionStart ?? el.value.length, el.selectionEnd ?? el.value.length, "end");
  el.dispatchEvent(new Event("input", { bubbles: true }));
  return true;
}
