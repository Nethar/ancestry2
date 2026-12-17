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
};

const DETAILS: Record<string, string> = {
  cause: "příčina",
  officiant: "oddávající",
  witnesses: "svědci",
  godparent: "kmotr",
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
