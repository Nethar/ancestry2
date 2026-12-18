// Polština a portugalština: výběr jazyka v Nastavení ukáže přeložené hlavní okno.
// Cizí jazyk se neukládá (Zrušit), aby další testy začínaly česky.
import { test } from "node:test";
import { byText, click, inModal, gone, el, By, useApp } from "./helpers.mjs";

useApp();

const settingsButton = By.css("header button[title='Nastavení']");
const pick = (code) => click(By.css(`#settings-language option[value='${code}']`));
const cancel = async (label) => {
  await (await inModal(By.xpath(`.//button[normalize-space(.)='${label}']`))).click();
  await gone(By.css("[aria-modal]"));
};

test("polština a portugalština v hlavním okně", async () => {
  await click(settingsButton);
  await pick("pl");
  await el(byText("Otwórz…", "button"));
  await el(byText("Narzędzia ▾", "button"));
  await cancel("Anuluj");
  await el(byText("Otevřít rodokmen…", "button"));

  await click(settingsButton);
  await pick("pt");
  await el(byText("Abrir…", "button"));
  await el(byText("Ferramentas ▾", "button"));
  await cancel("Cancelar");
  await el(byText("Otevřít rodokmen…", "button"));
});
