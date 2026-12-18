// Ukázka testu samostatné funkce: nabídka Nápověda › O programu.
// Vzor pro testy dalších funkcí (každá funkce má svůj soubor).
import { test } from "node:test";
import { byText, click, containing, driver, el, gone, inModal, By, useApp, menu } from "./helpers.mjs";

useApp();

test("O programu z nabídky Nápověda", async () => {
  await menu("Nápověda", "O programu");
  await el(containing("Martin „Nethar“ Doležal"));
  await el(byText("zdrojový kód", "button"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});

test("z okna O programu jde otevřít Podpořte Atavii", async () => {
  await menu("Nápověda", "O programu");
  await click(byText("Podpořte Atavii", "button"));
  await el(containing("Líbí se vám program Atavia?"));
  // okno podpory leží nad oknem O programu: zavře se poslední Zavřít, pak to druhé
  const closes = await driver.findElements(byText("Zavřít", "button"));
  await closes[closes.length - 1].click();
  await gone(containing("Líbí se vám program Atavia?"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});
