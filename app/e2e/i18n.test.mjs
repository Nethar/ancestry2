// Volba jazyka v Nastavení: okno se přepne hned, Zrušit vrátí původní jazyk.
import { test } from "node:test";
import { byText, click, el, inModal, gone, By, useApp } from "./helpers.mjs";

useApp();

const settingsButton = (title) => By.css(`header button[title='${title}']`);
const pick = (code) => click(By.css(`#settings-language option[value='${code}']`));

test("přepnutí jazyka a návrat zpět", async () => {
  await click(settingsButton("Nastavení"));
  await pick("sk");
  await el(byText("Otvoriť…", "button"));
  await (await inModal(By.xpath(".//button[normalize-space(.)='Zrušiť']"))).click();
  await gone(By.css("[aria-modal]"));
  await el(byText("Otevřít…", "button"));

  await click(settingsButton("Nastavení"));
  await pick("en");
  await (await inModal(By.xpath(".//button[normalize-space(.)='Save']"))).click();
  await gone(By.css("[aria-modal]"));
  await el(byText("Open…", "button"));
  await el(byText("Tools ▾", "button"));

  await click(settingsButton("Settings"));
  await pick("cs");
  await (await inModal(By.xpath(".//button[normalize-space(.)='Uložit']"))).click();
  await gone(By.css("[aria-modal]"));
  await el(byText("Otevřít…", "button"));
});
