// Rychlá tlačítka v liště: + Muž, + Žena a Hledat.
import { test } from "node:test";
import { assert, By, byText, click, containing, driver, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

test("+ Žena předvyplní pohlaví a Hledat přejde do seznamu", async () => {
  await newTreeWithPerson();
  await click(byText("+ Žena", "button"));
  await modal();
  const female = await inModal(By.xpath(".//label[contains(., 'žena')]/input"));
  assert.ok(await female.isSelected(), "pohlaví žena je předvyplněné");
  await (await inModal(By.css('input[placeholder="Jméno"]'))).sendKeys("Marie");
  await (await inModal(By.css('input[placeholder="Příjmení"]'))).sendKeys("Hledaná");
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Marie Hledaná", "h1"));

  await click(byText("Hledat", "button"));
  const search = await el(By.css("input.search"));
  assert.equal(await driver.executeScript("return document.activeElement === arguments[0]", search), true);
  await search.sendKeys("Hledan");
  await gone(containing("Testovací", "li"));
});
