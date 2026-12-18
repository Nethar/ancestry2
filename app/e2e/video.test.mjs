// Video z rodokmenu (tlačítko na kartě osoby a nabídka Export).
import { test } from "node:test";
import { By, byText, click, containing, driver, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

test("video z karty osoby: koncepty, náhled a formát", async () => {
  await newTreeWithPerson();
  await click(byText("Video", "button"));
  await modal();
  // nový rodokmen nemá předky ani místa: strom a mapa řeknou proč
  await (await inModal(By.xpath(".//label[contains(., 'Rodokmen roste')]/input"))).click();
  await el(containing("Osoba nemá v rodokmenu žádné předky."));
  await (await inModal(By.xpath(".//label[contains(., 'Cesta rodiny')]/input"))).click();
  await el(containing("nemají souřadnice"));
  // rodina v číslech jde vždy: náhled se kreslí
  await (await inModal(By.xpath(".//label[contains(., 'Rodina v číslech')]/input"))).click();
  const canvas = await el(By.css("[aria-modal] canvas"));
  // náhled na výšku (9:16)
  await driver.wait(
    async () => (await canvas.getAttribute("height")) / (await canvas.getAttribute("width")) > 1.5,
    10000,
    "náhled se nevykreslil na výšku",
  );
  // na šířku
  const select = await inModal(By.xpath(".//label[contains(., 'Formát')]/select"));
  await select.sendKeys("Na šířku 16:9");
  await driver.wait(
    async () => (await canvas.getAttribute("width")) / (await canvas.getAttribute("height")) > 1.5,
    10000,
    "náhled se nepřepnul na šířku",
  );
  await el(byText("Uložit video…", "button"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));

  await click(byText("Export ▾", "button"));
  await click(byText("Video z rodokmenu…", "button"));
  await modal();
  await el(By.css("[aria-modal] canvas"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});
