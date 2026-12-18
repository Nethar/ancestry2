// Údaje o rodokmenu (Rodokmen › Údaje o rodokmenu): úprava a vrácení přes Zpět.
import { test } from "node:test";
import { By, Key, byText, click, containing, el, gone, newTreeWithPerson, type, useApp, menu } from "./helpers.mjs";

useApp();

test("údaje o rodokmenu jdou upravit a vrátit", async () => {
  await newTreeWithPerson();
  await menu("Rodokmen", "Údaje o rodokmenu");
  await el(containing("Zatím nevyplněno"));
  await click(byText("Upravit", "button"));
  await type(By.xpath("//label[span='Autor']/input"), "Jan Testovací");
  await type(By.xpath("//label[span='Spolupracovali']/textarea"), "Marie Testovací");
  await click(byText("Hotovo", "button"));
  await el(byText("Jan Testovací", "td"));
  await el(byText("Marie Testovací", "td"));
  await click(By.css('button[title^="Zpět: úprava údajů o rodokmenu"]'));
  await el(containing("Zatím nevyplněno"));
  await gone(byText("Marie Testovací", "td"));

  // úpravu uloží i klávesa Esc (bez otázky, jako zavření okna)
  await click(byText("Upravit", "button"));
  const author = await el(By.xpath("//label[span='Autor']/input"));
  await author.sendKeys("Eva Testovací");
  await author.sendKeys(Key.ESCAPE);
  await el(byText("Eva Testovací", "td"));
});
