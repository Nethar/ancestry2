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
    By.xpath(`${editor}//div[contains(concat(' ',@class,' '),' event ')][.//span[normalize-space(.)='Úmrtí']]//input[contains(@class,'date')]`),
  );
  await death.sendKeys("5.11.1975", Key.TAB);
  await gone(By.xpath("//span[contains(@class,'flag') and normalize-space(.)='žije']"));

  // Zpět vrátí úmrtí i ve formuláři na kartě
  await click(By.css('button[title^="Zpět:"]'));
  await el(By.xpath("//span[contains(@class,'flag') and normalize-space(.)='žije']"));
  const again = await el(
    By.xpath(`${editor}//div[contains(concat(' ',@class,' '),' event ')][.//span[normalize-space(.)='Úmrtí']]//input[contains(@class,'date')]`),
  );
  await driver.wait(async () => (await again.getAttribute("value")) === "", 5000, "datum úmrtí se po Zpět nevymazalo");
  await el(containing("Josef Testovací", "h1"));
});

test("rozepsaná změna se uloží i při přechodu na jinou osobu", async () => {
  // druhá osoba přes tlačítko + Osoba v seznamu
  await click(byText("+ Přidat otce", "button"));
  await (await el(By.css('[aria-modal] input[placeholder="Jméno"]'))).sendKeys("Karel");
  await click(By.xpath("//*[@aria-modal]//button[normalize-space(.)='Přidat']"));
  await gone(By.css("[aria-modal]"));
  const surname = await el(By.xpath(`${editor}//input[@placeholder='Příjmení']`));
  await surname.sendKeys(Key.END, "ová");
  // bez opuštění políčka rovnou na otce
  await click(By.xpath("//button[contains(@class,'chip')][contains(normalize-space(.), 'Karel')]"));
  await el(containing("Karel", "h1"));
  await click(By.xpath("//button[contains(normalize-space(.), 'Testovacíová')]"));
  await el(containing("Josef Testovacíová", "h1"));
});


test("zaškrtnutí Uzamčeno na kartě hned zamkne údaje, bez chybové hlášky", async () => {
  // malé okno, aby karta rolovala; zamknutí nesmí posunout obsah
  await driver.manage().window().setRect({ width: 1000, height: 500 });
  const lock = await el(By.xpath(`${editor}//label[normalize-space(.)='uzamčeno']/input`));
  await driver.executeScript("arguments[0].scrollIntoView({block:'center'})", lock);
  await driver.sleep(300);
  const top = () => driver.executeScript("return arguments[0].getBoundingClientRect().top", lock);
  const before = await top();
  await lock.click();
  await el(By.xpath("//span[contains(@class,'flag') and normalize-space(.)='uzamčeno']"));
  await driver.sleep(600);
  assert.ok(Math.abs((await top()) - before) < 2, `zamknutí posunulo kartu o ${(await top()) - before} px`);
  const given = await el(By.xpath(`${editor}//input[@placeholder='Jméno']`));
  assert.equal(await given.isEnabled(), false, "jméno uzamčené osoby nejde psát");
  assert.equal((await driver.findElements(By.css(".error, [role=alert]"))).length, 0, "žádná chyba");
  // odemknutí údaje zase povolí
  await click(By.xpath(`${editor}//label[normalize-space(.)='uzamčeno']/input`));
  await driver.wait(async () => given.isEnabled(), 5000, "po odemknutí jde jméno psát");
});
