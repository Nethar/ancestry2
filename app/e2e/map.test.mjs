// Mapa: místa se souřadnicemi, osoby u místa, místa bez souřadnic. Data jsou syntetická.
import { test } from "node:test";
import { assert, By, byText, click, containing, driver, el, gone, inModal, modal, useApp } from "./helpers.mjs";
import { closeModal, openTool } from "./search-data.mjs";

useApp();

async function addResidence(place, from) {
  await click(byText("Upravit", "button"));
  await modal();
  const section = await inModal(By.css('.periods[data-kind="residence"]'));
  await (await section.findElement(byText("+ Přidat", "button"))).click();
  const rows = await section.findElements(By.css(".row:not(.second)"));
  const row = rows[rows.length - 1];
  await (await row.findElement(By.css("input.main"))).sendKeys(place);
  await (await row.findElement(By.css('input[aria-label="Od"]'))).sendKeys(from);
  const save = await inModal(byText("Uložit", "button"));
  await driver.executeScript("arguments[0].scrollIntoView({ block: 'center' }); arguments[0].click()", save);
  await gone(By.css("[aria-modal]"));
}

test("rodokmen s bydlišti", async () => {
  await click(byText("Nový", "button"));
  await modal();
  await (await inModal(By.css('input[placeholder="Jméno"]'))).sendKeys("Marie");
  await (await inModal(By.css('input[placeholder="Příjmení"]'))).sendKeys("Mapová");
  await (await inModal(By.xpath(".//label[contains(., 'žena')]/input"))).click();
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Marie Mapová", "h1"));
  await addResidence("Olomouc", "1950");
  await addResidence("Zlín", "1970");
});

test("mapa bez souřadnic", async () => {
  // bez podkladu z internetu: testy nic nestahují
  await driver.executeScript("localStorage.setItem('mapOnline', '0')");
  await openTool("Mapa…");
  const online = await inModal(By.xpath('.//label[contains(., "podklad z internetu")]/input'));
  if (await online.isSelected()) await online.click();
  await el(containing("Žádné místo zatím nemá souřadnice"));
  await el(containing("2 události jsou v místech bez souřadnic"));
  await closeModal();
});

test("místa se souřadnicemi a stěhování", async () => {
  await openTool("Správa míst…");
  for (const [name, coords] of [["Olomouc", "49.594, 17.251"], ["Zlín", "49.226, 17.667"]]) {
    await (await inModal(By.xpath(`.//ul[@role="listbox"]//button[.//span[normalize-space(.)="${name}"]]`))).click();
    await driver.wait(async () => (await (await inModal(By.id("place-name"))).getAttribute("value")) === name, 5000);
    await (await inModal(By.id("place-coords"))).sendKeys(coords);
    await (await inModal(byText("Uložit", "button"))).click();
    await driver.wait(async () => (await (await inModal(By.id("place-coords"))).getAttribute("value")).startsWith(coords.slice(0, 4)), 5000);
  }
  await closeModal();

  await openTool("Mapa…");
  await el(containing("2 místa na mapě, 1 osoba se stěhovala"));
  assert.equal((await driver.findElements(By.css(".map circle.place"))).length, 2);
  assert.equal((await driver.findElements(By.css(".map line.path"))).length, 1);
  // tile se nestahují, když je podklad vypnutý
  assert.equal((await driver.findElements(By.css(".map img.tile"))).length, 0);
  await driver.executeScript(
    "document.querySelector('.map circle[aria-label=\"Zlín\"]').dispatchEvent(new MouseEvent('click', { bubbles: true }))",
  );
  await el(containing("Zlín", "h3"));
  await el(containing("Marie Mapová", "button"));
  await closeModal();
});
