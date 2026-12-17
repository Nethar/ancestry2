// Polština a portugalština: přepnutí jazyka ukáže přeložené hlavní okno.
import { test } from "node:test";
import { byText, click, inModal, gone, el, By, useApp } from "./helpers.mjs";

useApp();

const settingsButton = (title) => By.css(`header button[title='${title}']`);
const pick = (code) => click(By.css(`#settings-language option[value='${code}']`));
const saveAs = async (label) => {
  await (await inModal(By.xpath(`.//button[normalize-space(.)='${label}']`))).click();
  await gone(By.css("[aria-modal]"));
};

test("polština a portugalština v hlavním okně", async () => {
  await click(settingsButton("Nastavení"));
  await pick("pl");
  await saveAs("Zapisz");
  await el(byText("Otwórz…", "button"));
  await el(byText("Narzędzia ▾", "button"));

  await click(settingsButton("Ustawienia"));
  await pick("pt");
  await saveAs("Guardar");
  await el(byText("Abrir…", "button"));
  await el(byText("Ferramentas ▾", "button"));

  await click(settingsButton("Definições"));
  await pick("cs");
  await saveAs("Uložit");
  await el(byText("Otevřít…", "button"));
});
