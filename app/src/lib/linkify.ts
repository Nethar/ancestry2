// Odkazy v textu poznámek: adresy https://…, www.… a zápis [text](adresa)
// (jak je píší i jiné programy, např. Ncestry). Zbytek zůstává obyčejný text.

export type TextPart = { text: string; url?: string };

const LINK = /\[([^\]\n]+)\]\((https?:\/\/[^\s)]+)\)|\b((?:https?:\/\/|www\.)[^\s<>"']+)/gi;
/** Interpunkce na konci adresy patří spíš do věty („viz https://…/x.“). */
const TRAILING = /[.,;:!?)\]}'"»“]+$/;

export function linkify(text: string): TextPart[] {
  const parts: TextPart[] = [];
  let last = 0;
  for (const m of text.matchAll(LINK)) {
    const start = m.index ?? 0;
    let label: string;
    let url: string;
    let end: number;
    if (m[1] !== undefined) {
      label = m[1];
      url = m[2];
      end = start + m[0].length;
    } else {
      let raw = m[3];
      const trail = raw.match(TRAILING)?.[0] ?? "";
      // uzavírací závorka zůstane, když je v adrese i otevírací (Wikipedie)
      const keepParen = trail.startsWith(")") && raw.includes("(");
      if (trail && !keepParen) raw = raw.slice(0, -trail.length);
      label = raw;
      url = raw.toLowerCase().startsWith("www.") ? `https://${raw}` : raw;
      end = start + raw.length;
    }
    if (start > last) parts.push({ text: text.slice(last, start) });
    parts.push({ text: label, url });
    last = end;
  }
  if (last < text.length) parts.push({ text: text.slice(last) });
  return parts;
}
