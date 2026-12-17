// Poslední hledání: po přechodu na osobu a novém otevření okna zůstanou dotaz i výsledky.
import type { DateField, DateMode, SearchResult, TextField } from "./api";

export const last = $state({
  tab: "text" as "text" | "date",
  text: "",
  fields: ["given", "surname", "birth_surname"] as TextField[],
  /** U míst hledat i v jiných názvech a nadřazených místech. */
  placeHierarchy: true,
  dateFields: ["birth"] as DateField[],
  mode: "exact" as DateMode,
  from: "",
  to: "",
  result: null as SearchResult | null,
  /** Verze rodokmenu, ke které výsledky patří. */
  version: -1,
});
