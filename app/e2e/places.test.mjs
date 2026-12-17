// Správa míst: údaje místa, další názvy, sloučení variant a smazání nepoužitého místa.
// Data jsou syntetická.
import { test } from "node:test";
import { assert, By, byText, click, containing, driver, el, gone, inModal, modal, useApp } from "./helpers.mjs";
import { closeModal, openTool } from "./search-data.mjs";

useApp();

/** Přidá osobě bydliště v daném místě. */
async function addResidence(place) {
  await click(byText("Upravit", "button"));
  await modal();
  const section = await inModal(By.css('.periods[data-kind="residence"]'));
  await (await section.findElement(byText("+ Přidat", "button"))).click();
  const rows = await section.findElements(By.css(".row:not(.second)"));
  await (await rows[rows.length - 1].findElement(By.css("input.main"))).sendKeys(place);
  const save = await inModal(byText("Uložit", "button"));
  await driver.executeScript("arguments[0].scrollIntoView({ block: 'center' }); arguments[0].click()", save);
  await gone(By.css("[aria-modal]"));
}

async function selectPlace(name) {
  const item = await inModal(By.xpath(`.//ul[@role="listbox"]//button[.//span[normalize-space(.)=${JSON.stringify(name)}]]`));
  await item.click();
  await driver.wait(async () => (await (await inModal(By.id("place-name"))).getAttribute("value")) === name, 5000);
}

test("rodokmen se dvěma variantami místa", async () => {
  await click(byText("Nový", "button"));
  await modal();
  await (await inModal(By.css('input[placeholder="Jméno"]'))).sendKeys("Jan");
  await (await inModal(By.css('input[placeholder="Příjmení"]'))).sendKeys("Místný");
  await (await inModal(By.xpath(".//label[contains(., 'muž')]/input"))).click();
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Jan Místný", "h1"));
  await addResidence("Brandýs n. Labem");
  await addResidence("Brandýs nad Labem");
});

test("údaje místa a další názvy", async () => {
  await openTool("Správa míst…");
  await el(containing("2 místa"));
  await selectPlace("Brandýs nad Labem");
  await (await inModal(By.id("place-kind"))).sendKeys("město");
  await (await inModal(By.id("place-coords"))).sendKeys("50°11′ N, 14°40′ E");
  await (await inModal(By.id("place-parent"))).sendKeys("Středočeský kraj");
  await (await inModal(byText("+ Přidat název", "button"))).click();
  await (await inModal(By.css('table.names input[aria-label="Název"]'))).sendKeys("Brandeis an der Elbe");
  await (await inModal(By.css('table.names input[aria-label="Jazyk"]'))).sendKeys("de");
  await (await inModal(byText("Uložit", "button"))).click();
  await el(containing("Středočeský kraj", "div"));
  // nadřazený kraj se založil jako nové místo
  await el(containing("3 místa"));
  await selectPlace("Brandýs nad Labem");
  assert.equal(await (await inModal(By.id("place-coords"))).getAttribute("value"), "50.18333, 14.66667");
  assert.equal(
    await (await inModal(By.css('table.names input[aria-label="Název"]'))).getAttribute("value"),
    "Brandeis an der Elbe",
  );
});

test("sloučení variant", async () => {
  await (await inModal(By.xpath('.//label[contains(., "Jen možné varianty")]/input'))).click();
  await el(containing("2 místa"));
  await selectPlace("Brandýs nad Labem");
  await (await inModal(By.xpath('.//label[contains(@class, "check")][contains(., "Brandýs n. Labem")]/input'))).click();
  await (await inModal(byText("Sloučit 1 místo do tohoto", "button"))).click();
  await el(containing("0 míst"));
  await (await inModal(By.xpath('.//label[contains(., "Jen možné varianty")]/input'))).click();
  await el(containing("2 místa"));
  await selectPlace("Brandýs nad Labem");
  const names = await driver.executeScript(
    "return [...document.querySelectorAll('table.names input[aria-label=\"Název\"]')].map((i) => i.value)",
  );
  assert.deepEqual(names.sort(), ["Brandeis an der Elbe", "Brandýs n. Labem"]);
  await closeModal();
  // obě bydliště mají teď stejný název
  const places = await driver.executeScript(
    "return [...document.querySelectorAll('dl.events dt')].filter((d) => d.textContent.trim() === 'Bydliště').map((d) => d.nextElementSibling.textContent.trim())",
  );
  assert.equal(places.length, 2);
  for (const p of places) assert.match(p, /Brandýs nad Labem/);
});

test("smazání nepoužitého místa", async () => {
  await openTool("Správa míst…");
  await selectPlace("Středočeský kraj");
  await (await inModal(byText("Smazat místo", "button"))).click();
  await el(containing("1 místo"));
  await selectPlace("Brandýs nad Labem");
  assert.equal(await (await inModal(byText("Smazat místo", "button"))).isEnabled(), false);
  await closeModal();
});

test("souřadnice ze seznamu obcí", async () => {
  await addResidence("Tábor");
  await openTool("Správa míst…");
  await (await inModal(byText("Doplnit souřadnice…", "button"))).click();
  // návrhy se načítají až po otevření (Windows bývá pomalejší)
  const box = await el(By.css('table.proposals input[aria-label="Tábor"]'));
  assert.equal(await box.isSelected(), true);
  await (await inModal(By.xpath('.//button[starts-with(normalize-space(.), "Doplnit") and contains(., "místu")]'))).click();
  await el(containing("Pro místa bez souřadnic se v seznamu obcí nic nenašlo"));
  await (await inModal(byText("← Zpět na místo", "button"))).click();
  await selectPlace("Tábor");
  const coords = await (await inModal(By.id("place-coords"))).getAttribute("value");
  assert.match(coords, /^49\.4\d*, 14\.6/);

  // hledání u jednoho místa doplní i historické názvy
  // smazání pole tak, aby se o tom okno dozvědělo (clear() nevyvolá událost input)
  await driver.executeScript(
    "const i = document.getElementById('place-coords'); i.value = ''; i.dispatchEvent(new Event('input', { bubbles: true }))",
  );
  await (await inModal(byText("Najít", "button"))).click();
  await (await el(By.xpath('//ul[contains(@class, "hits")]//button[normalize-space(.)="Tábor"]'))).click();
  assert.match(await (await inModal(By.id("place-coords"))).getAttribute("value"), /^49\.4/);
  await closeModal();
});
