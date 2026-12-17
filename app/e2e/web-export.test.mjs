// Export webu: nabídka Export → Webové stránky, souhrn a ochrana soukromí.
import { test } from "node:test";
import { Key, assert, byText, click, containing, el, gone, inModal, newTreeWithPerson, By, useApp } from "./helpers.mjs";

useApp();

test("Okno exportu webu a ochrana soukromí", async () => {
  await newTreeWithPerson();
  await click(byText("Export ▾", "button"));
  await click(byText("Webové stránky…", "button"));
  await el(containing("Web bude mít 1 osobu"));

  // přísnější profil skryje u žijících datum narození
  // poslední profil v nabídce je „Pro veřejnost (velká ochrana)“
  await (await inModal(By.xpath(".//label[contains(., 'Profil')]/select"))).sendKeys(Key.END);
  await el(By.css('input[aria-label="Narození a křest: u žijících"]:checked'));

  // žijící osoby vůbec nezveřejnit
  await (await inModal(By.xpath(".//label[contains(., 'vůbec nedávat')]/input"))).click();
  await el(containing("Web bude mít 0 osob"));

  // řazení podle rodného příjmení se dá zapnout
  const maiden = await inModal(By.xpath(".//label[contains(., 'rodného příjmení')]/input"));
  await maiden.click();
  assert.equal(await maiden.isSelected(), true);

  await (await inModal(By.css('button[aria-label="Zavřít"]'))).click();
  await gone(By.css("[aria-modal]"));
});
