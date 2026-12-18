// Okna, ve kterých se upravují údaje, ukládají samy při zavření: tlačítkem Zavřít,
// křížkem, klávesou Esc i klikem mimo okno, bez otázky. Každé zavření se změnou
// je jeden krok, který jde vrátit tlačítkem Zpět. Syntetická data.
import { test } from "node:test";
import { assert, By, Key, byText, click, containing, driver, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

const undo = () => click(By.css('button[title^="Zpět:"]'));

async function editGiven(name) {
  await click(byText("Upravit", "button"));
  await modal();
  const given = await inModal(By.css('input[placeholder="Jméno"]'));
  await given.clear();
  await given.sendKeys(name);
  return given;
}

test("úprava osoby se uloží klávesou Esc i klikem mimo okno a jde vrátit", async () => {
  await newTreeWithPerson();

  // Esc: bez otázky, okno se zavře a změna je na kartě
  const given = await editGiven("Josef");
  await given.sendKeys(Key.ESCAPE);
  await gone(By.css("[aria-modal]"));
  await el(containing("Josef Testovací", "h1"));
  assert.equal((await driver.findElements(containing("Zahodit rozepsané změny?"))).length, 0);

  // klik mimo okno (na ztmavené pozadí v rohu)
  await editGiven("Karel");
  await driver.actions().move({ x: 5, y: 5 }).click().perform();
  await gone(By.css("[aria-modal]"));
  await el(containing("Karel Testovací", "h1"));

  // každé zavření je jeden krok Zpět
  await undo();
  await el(containing("Josef Testovací", "h1"));
  await undo();
  await el(containing("Jan Testovací", "h1"));

  // beze změn se okno zavře a nic se neuloží
  await click(byText("Upravit", "button"));
  await modal();
  await driver.actions().sendKeys(Key.ESCAPE).perform();
  await gone(By.css("[aria-modal]"));
  await el(containing("Jan Testovací", "h1"));
});

test("úprava svatby se uloží křížkem a jde vrátit", async () => {
  await click(byText("+ Přidat partnera", "button"));
  await modal();
  await (await inModal(By.css('input[placeholder="Jméno"]'))).sendKeys("Eva");
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Eva", "button"));

  await click(byText("upravit", "button"));
  await modal();
  // okno má jen Zavřít, žádné Zrušit ani Uložit
  assert.equal((await driver.findElements(By.xpath("//*[@aria-modal]//button[normalize-space(.)='Uložit' or normalize-space(.)='Zrušit']"))).length, 0);
  const date = await inModal(By.css("input.date"));
  await date.sendKeys("12.5.1921");
  await (await inModal(By.css("header button.close"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("12.5.1921"));

  await undo();
  await gone(containing("12.5.1921"));
});

test("změna ID se uloží tlačítkem Zavřít", async () => {
  await click(byText("změnit", "button"));
  await modal();
  const id = await inModal(By.css("input"));
  await id.clear();
  await id.sendKeys("A7");
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("ID A7"));
});
