// Nápověda (F1 podle otevřeného okna) a Tip dne v nabídce Nástroje.
import { test } from "node:test";
import { assert, byText, click, containing, driver, el, gone, inModal, newTreeWithPerson, By, Key, useApp } from "./helpers.mjs";

useApp();

const HELP = "https://ancestry.nethar.cz/napoveda.html";

/** Adresy, které by program otevřel v prohlížeči (testy prohlížeč neotevírají). */
async function opened() {
  return driver.executeScript("return window.__helpOpened.splice(0)");
}

async function pressF1() {
  await driver.actions().sendKeys(Key.F1).perform();
}

test("F1 otevře nápovědu k aktuálnímu oknu a Tip dne jde vypnout", async () => {
  await newTreeWithPerson();
  await driver.executeScript("window.__helpOpened = []");

  await pressF1();
  assert.deepEqual(await opened(), [`${HELP}#karta`]);

  await click(byText("Upravit", "button"));
  await el(By.css("[aria-modal]"));
  await pressF1();
  assert.deepEqual(await opened(), [`${HELP}#upravy`]);
  await (await inModal(By.css('button[aria-label="Zavřít"]'))).click();
  await gone(By.css("[aria-modal]"));

  await click(byText("Nástroje ▾", "button"));
  await click(byText("Nápověda (F1)", "button"));
  assert.deepEqual(await opened(), [HELP]);

  // Tip dne: listování a vypnutí při spuštění
  await click(byText("Nástroje ▾", "button"));
  await click(byText("Tip dne…", "button"));
  const counter = await el(containing("Tip ", "p"));
  const first = await counter.getText();
  await (await inModal(byText("Další tip →", "button"))).click();
  assert.notEqual(await (await el(containing("Tip ", "p"))).getText(), first);
  const box = await inModal(By.xpath(".//label[contains(., 'Zobrazovat tipy při spuštění')]/input"));
  assert.equal(await box.isSelected(), true);
  await box.click();
  assert.equal(await driver.executeScript("return localStorage.getItem('tipsAtStart')"), "false");
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await driver.executeScript("localStorage.removeItem('tipsAtStart')");
});

test("F1 najde kapitolu nápovědy i v jiném jazyce", async () => {
  await driver.executeScript("window.__helpOpened = []");
  await click(By.css("header button[title='Nastavení']"));
  await click(By.css("#settings-language option[value='en']"));
  await el(byText("Settings", "h2"));
  await pressF1();
  assert.deepEqual(await opened(), [`${HELP}#nastaveni`]);
  // náhled jazyka se Zrušit vrátí, další soubory testů začínají česky
  await (await inModal(byText("Cancel", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(byText("Nástroje ▾", "button"));
});
