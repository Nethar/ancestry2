// Tlačítko na kartě osoby: formulář vybrané osoby (stejné okno jako v nabídce Export).
import type { Feature } from "../types";
import PersonFormsDialog from "../person-forms/PersonFormsDialog.svelte";
import { tx } from "../person-forms/texts";

export const feature: Feature = {
  id: "person-form",
  get label() {
    return tx().cardButton;
  },
  get title() {
    return tx().cardButtonTitle;
  },
  menu: "person",
  order: 60,
  component: PersonFormsDialog,
};
