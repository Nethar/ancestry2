// Uzamčená osoba (jako v Ancestry 1): údaje a vazby nejde měnit, dokud se v úpravách
// nezruší zaškrtnutí Uzamčeno. Syntetická data.
import { test } from "node:test";
import { assert, By, byText, click, containing, driver, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

async function press(button) {
  await driver.executeScript("arguments[0].scrollIntoView({ block: 'center' })", button);
  await driver.executeScript("arguments[0].click()", button);
}

async function edit() {
  await click(byText("Upravit", "button"));
  await modal();
}

test("uzamčenou osobu nejde upravit, dokud se neodemkne", async () => {
  await newTreeWithPerson();
  await edit();
  await press(await inModal(By.xpath(".//label[contains(., 'uzamčeno')]/input")));
  await press(await inModal(byText("Zavřít", "button")));
  await gone(By.css("[aria-modal]"));
  await el(By.xpath("//span[contains(@class,'flag') and normalize-space(.)='uzamčeno']"));

  // vazby a ID na kartě jsou zakázané
  const addFather = await el(containing("Přidat otce", "button"));
  assert.equal(await addFather.isEnabled(), false);
  const changeId = await el(byText("změnit", "button"));
  assert.equal(await changeId.isEnabled(), false);

  // ve formuláři jsou údaje zamčené, po zrušení zaškrtnutí jdou upravit
  await edit();
  await inModal(containing("Osoba je uzamčená"));
  const given = await inModal(By.css('input[placeholder="Jméno"]'));
  assert.equal(await given.isEnabled(), false);
  await press(await inModal(By.xpath(".//label[contains(., 'uzamčeno')]/input")));
  assert.equal(await given.isEnabled(), true);
  await given.clear();
  await given.sendKeys("Josef");
  await press(await inModal(byText("Zavřít", "button")));
  await gone(By.css("[aria-modal]"));
  await el(containing("Josef Testovací", "h1"));
  assert.equal(await (await el(containing("Přidat otce", "button"))).isEnabled(), true);
});
