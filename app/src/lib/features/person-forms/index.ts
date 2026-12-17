import type { Feature } from "../types";
import PersonFormsDialog from "./PersonFormsDialog.svelte";

export const feature: Feature = {
  id: "person-forms",
  label: "Formuláře osob (PDF)…",
  title: "Formulář s údaji osoby k tisku a ručnímu doplnění: pro vybranou osobu, pro všechny, pro málo vyplněné, nebo prázdný",
  menu: "export",
  order: 60,
  component: PersonFormsDialog,
};
