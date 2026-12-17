// Tlačítko na kartě osoby: formulář vybrané osoby (stejné okno jako v nabídce Export).
import type { Feature } from "../types";
import PersonFormsDialog from "../person-forms/PersonFormsDialog.svelte";

export const feature: Feature = {
  id: "person-form",
  label: "Formulář",
  title: "Formulář s údaji osoby k tisku a ručnímu doplnění",
  menu: "person",
  order: 60,
  component: PersonFormsDialog,
};
