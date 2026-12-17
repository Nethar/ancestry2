// Údaje o rodokmenu na stránce O rodokmenu: úprava a vrácení přes Zpět.
import { test } from "node:test";
import { By, byText, click, containing, el, gone, newTreeWithPerson, type, useApp } from "./helpers.mjs";

useApp();

test("údaje o rodokmenu jdou upravit a vrátit", async () => {
  await newTreeWithPerson();
  await click(byText("O rodokmenu", "button"));
  await el(containing("Zatím nevyplněno"));
  await click(byText("Upravit", "button"));
  await type(By.xpath("//label[span='Autor']/input"), "Jan Testovací");
  await type(By.xpath("//label[span='Spolupracovali']/textarea"), "Marie Testovací");
  await click(byText("Uložit", "button"));
  await el(byText("Jan Testovací", "td"));
  await el(byText("Marie Testovací", "td"));
  await click(By.css('button[title^="Zpět: úprava údajů o rodokmenu"]'));
  await el(containing("Zatím nevyplněno"));
  await gone(byText("Marie Testovací", "td"));
});
