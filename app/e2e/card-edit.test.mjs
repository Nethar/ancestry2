// Úpravy přímo na kartě osoby (jako v Ancestry 1): bez tlačítka Upravit, změna
// se uloží po opuštění políčka a jde vrátit tlačítkem Zpět. Syntetická data.
import { test } from "node:test";
import { assert, By, byText, click, containing, driver, el, gone, Key, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp({ inlineCard: true });

const editor = "//div[contains(@class,'card-editor')]";

test("údaje osoby se upravují přímo na kartě a ukládají samy", async () => {
  await newTreeWithPerson();
  assert.equal((await driver.findElements(byText("Upravit", "button"))).length, 0, "karta je bez tlačítka Upravit");
  await el(By.xpath("//span[contains(@class,'flag') and normalize-space(.)='žije']"));

  // jméno: po opuštění políčka se změní nadpis karty
  const given = await el(By.xpath(`${editor}//input[@placeholder='Jméno']`));
  await given.clear();
  await given.sendKeys("Josef", Key.TAB);
  await el(containing("Josef Testovací", "h1"));

  // datum úmrtí do připraveného řádku: osoba už nežije
  const death = await el(
    By.xpath(`${editor}//div[contains(@class,'event')][.//span[normalize-space(.)='Úmrtí']]//input[contains(@class,'date')]`),
  );
  await death.sendKeys("5.11.1975", Key.TAB);
  await gone(By.xpath("//span[contains(@class,'flag') and normalize-space(.)='žije']"));

  // Zpět vrátí úmrtí i ve formuláři na kartě
  await click(By.css('button[title^="Zpět:"]'));
  await el(By.xpath("//span[contains(@class,'flag') and normalize-space(.)='žije']"));
  const again = await el(
    By.xpath(`${editor}//div[contains(@class,'event')][.//span[normalize-space(.)='Úmrtí']]//input[contains(@class,'date')]`),
  );
  await driver.wait(async () => (await again.getAttribute("value")) === "", 5000, "datum úmrtí se po Zpět nevymazalo");
  await el(containing("Josef Testovací", "h1"));
});
