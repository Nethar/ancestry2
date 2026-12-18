// Svazek s neznámým partnerem: partnera jde doplnit a děti zůstanou (Ancestry 1 „Změň partnera“).
// Syntetická data.
import { test } from "node:test";
import { By, byText, click, containing, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

async function addPerson(given) {
  await modal();
  const input = await inModal(By.css('input[placeholder="Jméno"]'));
  await input.clear();
  await input.sendKeys(given);
  await click(byText("Přidat", "button"));
  await gone(By.css("[aria-modal]"));
}

test("do svazku s neznámým partnerem jde partnera doplnit", async () => {
  await newTreeWithPerson();
  await click(containing("Přidat dítě", "button"));
  await addPerson("Synek");
  await el(containing("Partner neznámý"));
  await click(byText("doplnit partnera", "button"));
  await addPerson("Partnerka");
  await gone(containing("Partner neznámý"));
  // jeden svazek s partnerkou i dítětem
  await el(containing("Partnerka"));
  await el(containing("Synek"));
  await el(byText("přiřadit děti", "button"));
});
