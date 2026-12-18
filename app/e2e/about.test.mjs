// Ukázka testu samostatné funkce: nabídka Nástroje → O programu.
// Vzor pro testy dalších funkcí (každá funkce má svůj soubor).
import { test } from "node:test";
import { byText, click, containing, driver, el, gone, inModal, By, useApp } from "./helpers.mjs";

useApp();

test("O programu z nabídky Nástroje", async () => {
  await click(byText("Nástroje ▾", "button"));
  await click(byText("O programu", "button"));
  await el(containing("Martin „Nethar“ Doležal"));
  await el(byText("zdrojový kód", "button"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});

test("z okna O programu jde otevřít Podpořte Ancestry", async () => {
  await click(byText("Nástroje ▾", "button"));
  await click(byText("O programu", "button"));
  await click(byText("Podpořte Ancestry", "button"));
  await el(containing("Líbí se vám program Ancestry?"));
  // okno podpory leží nad oknem O programu: zavře se poslední Zavřít, pak to druhé
  const closes = await driver.findElements(byText("Zavřít", "button"));
  await closes[closes.length - 1].click();
  await gone(containing("Líbí se vám program Ancestry?"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});
