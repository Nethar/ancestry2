// Přidání osoby (+ Osoba ▾ → Přidat ženu), Ctrl+F do seznamu a Najít v liště.
import { test } from "node:test";
import { addWoman, assert, By, byText, click, containing, driver, el, gone, inModal, Key, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

test("Přidat ženu předvyplní pohlaví, Ctrl+F přejde do seznamu, Najít otevře rychlý skok", async () => {
  await newTreeWithPerson();
  // v liště už nejsou zdvojená tlačítka
  assert.equal((await driver.findElements(byText("+ Žena", "button"))).length, 0);
  await addWoman();
  await modal();
  const female = await inModal(By.xpath(".//label[contains(., 'žena')]/input"));
  assert.ok(await female.isSelected(), "pohlaví žena je předvyplněné");
  await (await inModal(By.css('input[placeholder="Jméno"]'))).sendKeys("Marie");
  await (await inModal(By.css('input[placeholder="Příjmení"]'))).sendKeys("Hledaná");
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Marie Hledaná", "h1"));

  await driver.actions().keyDown(Key.CONTROL).sendKeys("f").keyUp(Key.CONTROL).perform();
  const search = await el(By.css("input.search"));
  assert.equal(await driver.executeScript("return document.activeElement === arguments[0]", search), true);
  await search.sendKeys("Hledan");
  await gone(containing("Testovací", "li"));

  await click(By.css("header button.find"));
  await el(By.css('[role="dialog"] input[placeholder="Najít osobu nebo funkci…"]'));
  await driver.actions().sendKeys(Key.ESCAPE).perform();
  await gone(By.css('[role="dialog"] input[placeholder="Najít osobu nebo funkci…"]'));
});
