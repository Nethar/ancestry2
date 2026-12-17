// Převody mezi kartou osoby a daty formuláře.
import type { CardEvent, EventData, Name, PersonCard, PersonData, Sex } from "./types";

export function emptyName(kind: Name["kind"] = "Primary"): Name {
  return { given: "", surname: "", prefix_title: "", suffix_title: "", kind };
}

export function emptyEvent(kind: string): EventData {
  return { id: null, kind, date: "", place: "", description: "", details: [], citations: [] };
}

export function eventData(e: CardEvent): EventData {
  return {
    id: e.id,
    kind: e.kind,
    date: e.date,
    place: e.place,
    description: e.description,
    details: e.details.map((d) => ({ ...d })),
    primary: e.primary,
    citations: (e.citations ?? []).map((c) => ({ ...c })),
  };
}

export function cardToData(card: PersonCard): PersonData {
  return {
    sex: card.person.sex,
    living: card.person.living,
    locked: card.locked,
    names: card.names.length ? card.names.map((n) => ({ ...n })) : [emptyName()],
    events: card.events.map(eventData),
    attributes: card.attributes.map((a) => ({ kind: a.kind, value: a.value })),
    notes: card.notes.map((n) => ({ ...n })),
    groups: [...card.group_ids],
    citations: (card.citations ?? []).map((c) => ({ ...c })),
    person: { id: card.person.id, portrait: card.person.portrait },
  };
}

export function newPersonData(sex: Sex | null = null, surname = ""): PersonData {
  const name = emptyName();
  name.surname = surname;
  return {
    sex,
    living: true,
    locked: false,
    names: [name],
    events: [emptyEvent("birth"), emptyEvent("death")],
    attributes: [],
    notes: [],
  };
}
