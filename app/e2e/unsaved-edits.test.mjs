// Rozepsané úpravy osoby se klávesou Esc ani klikem mimo okno neztratí bez dotazu
// (v Ancestry 1 se každé pole ukládalo hned). Syntetická data.
import { test } from "node:test";
import { By, Key, byText, click, containing, driver, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

test("Esc v rozepsaném formuláři se nejdřív zeptá", async () => {
  await newTreeWithPerson();
  await click(byText("Upravit", "button"));
  await modal();
  const given = await inModal(By.css('input[placeholder="Jméno"]'));
  await given.clear();
  await given.sendKeys("Rozepsaný");

  await given.sendKeys(Key.ESCAPE);
  await inModal(containing("Zahodit rozepsané změny?"));
  await click(byText("Pokračovat v úpravách", "button"));
  await gone(containing("Zahodit rozepsané změny?"));
  // okno zůstalo otevřené i s textem
  await inModal(By.css('input[placeholder="Jméno"]'));

  await driver.actions().sendKeys(Key.ESCAPE).perform();
  await click(byText("Zahodit", "button"));
  await gone(By.css("[aria-modal]"));
  await el(containing("Testovací", "h1"));

  // beze změn se okno zavře rovnou
  await click(byText("Upravit", "button"));
  await modal();
  await driver.actions().sendKeys(Key.ESCAPE).perform();
  await gone(By.css("[aria-modal]"));
});
