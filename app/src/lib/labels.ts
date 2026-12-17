// Popisky pro kódy z jádra (druhy událostí, údajů, vztahů).
import { convertFileSrc } from "@tauri-apps/api/core";
import type { PersonRef, Sex } from "./types";

const EVENTS: Record<string, string> = {
  birth: "Narození",
  baptism: "Křest",
  death: "Úmrtí",
  burial: "Pohřeb",
  marriage: "Sňatek",
  divorce: "Rozvod",
  residence: "Bydliště",
  occupation: "Povolání",
  education: "Vzdělání",
  // další události z GEDCOM
  cremation: "Kremace",
  adoption: "Adopce",
  bar_mitzvah: "Bar micva",
  bat_mitzvah: "Bat micva",
  blessing: "Požehnání",
  adult_christening: "Křest v dospělosti",
  confirmation: "Biřmování",
  first_communion: "První svaté přijímání",
  ordination: "Svěcení",
  naturalization: "Udělení občanství",
  emigration: "Vystěhování",
  immigration: "Přistěhování",
  census: "Sčítání lidu",
  probate: "Dědické řízení",
  will: "Závěť",
  graduation: "Absolutorium",
  retirement: "Odchod do důchodu",
  military: "Vojenská služba",
  religion: "Vyznání",
  event: "Událost",
  engagement: "Zasnoubení",
  marriage_banns: "Ohlášky",
  marriage_contract: "Svatební smlouva",
  marriage_license: "Povolení k sňatku",
  marriage_settlement: "Předmanželská smlouva",
  annulment: "Prohlášení manželství za neplatné",
  divorce_filed: "Žádost o rozvod",
};

const DETAILS: Record<string, string> = {
  cause: "příčina",
  officiant: "oddávající",
  witnesses: "svědci",
  godparent: "kmotr",
  source: "pramen",
};

const ATTRIBUTES: Record<string, string> = {
  email: "E-mail",
  phone: "Telefon",
  web: "Web",
  religion: "Vyznání",
  nationality: "Národnost",
  citizenship: "Státní občanství",
};

const UNIONS: Record<string, string> = {
  partners: "Partneři",
  married: "Manželství",
  divorced: "Rozvedené manželství",
};

const RELATIONS: Record<string, string> = {
  birth: "",
  adopted: "adoptivní",
  step: "nevlastní",
  foster: "pěstounská",
};

export const eventLabel = (kind: string) => EVENTS[kind] ?? kind;
export const detailLabel = (kind: string) => DETAILS[kind] ?? kind;
export const unionLabel = (kind: string) => UNIONS[kind] ?? kind;
export const relationLabel = (kind: string) => RELATIONS[kind] ?? kind;

export function attributeLabel(kind: string, label: string | null): string {
  if (label) return label;
  const custom = /^custom(\d)$/.exec(kind);
  if (custom) return `Vlastní údaj ${custom[1]}`;
  return ATTRIBUTES[kind] ?? kind;
}

export function lifespan(p: { birth: string | null; death: string | null }): string {
  const b = p.birth ? `* ${p.birth}` : "";
  const d = p.death ? `† ${p.death}` : "";
  return [b, d].filter(Boolean).join("  ");
}

/** Rodová podoba slova podle pohlaví (narozen/narozena …). */
export function bySex(sex: Sex, male: string, female: string, unknown = male): string {
  return sex === "Male" ? male : sex === "Female" ? female : unknown;
}

/** Adresa obrázku uloženého v rodokmenu (fotka, dokument, portrét). */
export function mediaUrl(id: number): string {
  return convertFileSrc(String(id), "media");
}

export function displayName(p: PersonRef | null): string {
  return p?.name || "(bez jména)";
}

/** Druhy událostí osoby nabízené ve formuláři. */
export const PERSON_EVENT_KINDS = [
  "birth",
  "baptism",
  "death",
  "burial",
  "residence",
  "occupation",
  "education",
];

/** Druhy událostí svazku. */
export const FAMILY_EVENT_KINDS = ["marriage", "divorce"];

/** Doplňující údaje nabízené k jednotlivým druhům událostí. */
export const EVENT_DETAILS: Record<string, string[]> = {
  baptism: ["godparent", "officiant"],
  death: ["cause"],
  burial: [],
  marriage: ["officiant", "witnesses"],
};

export const ATTRIBUTE_KINDS = ["religion", "nationality", "citizenship", "email", "phone", "web"];

export const UNION_KINDS = ["married", "partners", "divorced"];

/** Ženská podoba příjmení pro předvyplnění (Novák → Nováková, Novotný → Novotná). */
export function femaleSurname(surname: string): string {
  const s = surname.trim();
  if (!s || /ová$|á$/i.test(s)) return s;
  if (/ý$/.test(s)) return s.slice(0, -1) + "á";
  if (/[aeě]$/i.test(s)) return s.slice(0, -1) + "ová";
  return s + "ová";
}

/** Mužská podoba příjmení pro předvyplnění (Nováková → Novák, Novotná → Novotný). */
export function maleSurname(surname: string): string {
  const s = surname.trim();
  if (/ová$/.test(s)) return s.slice(0, -3);
  if (/á$/.test(s)) return s.slice(0, -1) + "ý";
  return s;
}
