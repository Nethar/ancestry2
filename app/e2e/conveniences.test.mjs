// Drobnosti z Ancestry 1 ve formuláři osoby: Enter přeskočí na další pole,
// příjmení na -á přepne pohlaví na ženu, u přesného data je den v týdnu. Syntetická data.
import { test } from "node:test";
import { assert, By, click, containing, driver, el, inModal, Key, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

test("Enter, příjmení na -á a den v týdnu ve formuláři nové osoby", async () => {
  await newTreeWithPerson();
  await click(containing("Přidat dítě", "button"));
  await modal();
  const given = await inModal(By.css('input[placeholder="Jméno"]'));
  await given.clear();
  await given.sendKeys("Marie", Key.ENTER);
  // Enter přesunul kurzor do příjmení
  const active = await driver.switchTo().activeElement();
  assert.equal(await active.getAttribute("placeholder"), "Příjmení");
  await active.sendKeys("Nováková", Key.TAB);
  const female = await inModal(By.xpath(".//label[contains(., 'žena')]/input"));
  assert.equal(await female.isSelected(), true);

  const date = await inModal(By.css('input.date'));
  await date.sendKeys("12.3.1890");
  await inModal(By.xpath(".//span[contains(@class,'weekday') and normalize-space(.)='středa']"));
});
