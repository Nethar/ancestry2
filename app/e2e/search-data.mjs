// Společná syntetická data pro testy hledání, skupin, hromadných operací a kontroly:
// Jan Testovací (* 1900, Třebíč) a jeho otec Josef (* 1950, tedy mladší než syn).
import { By, byText, click, containing, el, gone, inModal, modal } from "./helpers.mjs";

async function fillPerson(given, surname, date, place) {
  await modal();
  const g = await inModal(By.css('input[placeholder="Jméno"]'));
  await g.clear();
  await g.sendKeys(given);
  const s = await inModal(By.css('input[placeholder="Příjmení"]'));
  await s.clear();
  await s.sendKeys(surname);
  await (await inModal(By.css('input.date'))).sendKeys(date);
  await (await inModal(By.css('input[placeholder="Místo"]'))).sendKeys(place);
}

export async function familyTree() {
  await click(byText("Nový", "button"));
  await fillPerson("Jan", "Testovací", "1900", "Třebíč");
  await (await inModal(By.xpath(".//label[contains(., 'muž')]/input"))).click();
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Jan Testovací", "h1"));

  await click(byText("+ Přidat otce", "button"));
  await fillPerson("Josef", "Testovací", "1950", "Brno");
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("2 z 2 osob"));
}

/** Otevře funkci z nabídky Nástroje (nebo jiné). */
export async function openTool(label, menu = "Nástroje ▾") {
  await click(byText(menu, "button"));
  await click(byText(label, "button"));
  return modal();
}

export async function closeModal() {
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
}
