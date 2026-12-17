// Nástroje → Podpořte Ancestry a Zkontrolovat aktualizace.
import { test } from "node:test";
import {
  By,
  byText,
  click,
  containing,
  driver,
  el,
  gone,
  inModal,
  useApp,
} from "./helpers.mjs";

useApp();

test("Podpořte Ancestry", async () => {
  await click(byText("Nástroje ▾", "button"));
  await click(byText("Podpořte Ancestry", "button"));
  await el(containing("Líbí se vám program Ancestry?"));
  await el(containing("nethar.cz", "button"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});

test("ruční kontrola aktualizací ukáže výsledek", async () => {
  await click(byText("Nástroje ▾", "button"));
  await click(byText("Zkontrolovat aktualizace…", "button"));
  await el(containing("Nainstalovaná verze"));
  // bez připojení nebo s nejnovější verzí se objeví Zavřít, s novou verzí Později
  // okno se po dokončení kontroly překreslí, takže tlačítko může mezitím zastarat
  const close = By.xpath(
    ".//button[normalize-space(.)='Zavřít' or normalize-space(.)='Později']",
  );
  await driver.wait(async () => {
    try {
      await (await inModal(close)).click();
      return true;
    } catch (e) {
      if (
        e.name === "StaleElementReferenceError" ||
        e.name === "NoSuchElementError"
      )
        return false;
      throw e;
    }
  }, 15000);
  await gone(By.css("[aria-modal]"));
});
