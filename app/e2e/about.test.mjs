// Ukázka testu samostatné funkce: nabídka Nástroje → O programu.
// Vzor pro testy dalších funkcí (každá funkce má svůj soubor).
import { test } from "node:test";
import { byText, click, containing, el, gone, inModal, By, useApp } from "./helpers.mjs";

useApp();

test("O programu z nabídky Nástroje", async () => {
  await click(byText("Nástroje ▾", "button"));
  await click(byText("O programu", "button"));
  await el(containing("Martin „Nethar“ Doležal"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});
