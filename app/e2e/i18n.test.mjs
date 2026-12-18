// Volba jazyka v Nastavení: okno se přepne hned jako náhled, Zrušit vrátí původní jazyk.
// Test jiný jazyk neukládá (Uložit), aby další soubory testů začínaly česky.
import { test } from "node:test";
import { byText, click, el, inModal, gone, By, useApp } from "./helpers.mjs";

useApp();

const settingsButton = (title) => By.css(`header button[title='${title}']`);
const pick = (code) => click(By.css(`#settings-language option[value='${code}']`));
const cancel = async (label) => {
  await (await inModal(By.xpath(`.//button[normalize-space(.)='${label}']`))).click();
  await gone(By.css("[aria-modal]"));
};

test("náhled jazyka a návrat zpět", async () => {
  await click(settingsButton("Nastavení"));
  await pick("sk");
  await el(byText("Otvoriť…", "button"));
  await cancel("Zrušiť");
  await el(byText("Otevřít rodokmen…", "button"));

  await click(settingsButton("Nastavení"));
  await pick("en");
  await el(byText("Open…", "button"));
  await el(byText("Tools ▾", "button"));
  await pick("cs");
  await el(byText("Otevřít rodokmen…", "button"));
  await pick("en");
  await cancel("Cancel");
  await el(byText("Otevřít rodokmen…", "button"));
  await el(byText("Soubor", "button"));
});
