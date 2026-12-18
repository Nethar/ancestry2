// Kalendář u pole data ve formuláři osoby: přesné datum i v dávných letech,
// psaní rukou zůstává. Syntetická data.
import { test } from "node:test";
import { assert, By, click, containing, driver, el, gone, inModal, Key, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

test("kalendář u data ve formuláři nové osoby", async () => {
  await newTreeWithPerson();
  await click(containing("Přidat dítě", "button"));
  await modal();
  const date = await inModal(By.css("input.date"));

  await date.sendKeys("okolo 1850");

  // kalendář se otevře na roce z pole a jde v něm vybrat i datum z 16. století
  await (await inModal(By.css("button.date-pick"))).click();
  const year = await inModal(By.css(".picker input.year"));
  assert.equal(await year.getAttribute("value"), "1850");
  await year.sendKeys(Key.chord(Key.CONTROL, "a"));
  await year.sendKeys(Key.BACK_SPACE);
  await year.sendKeys("1523");
  await (await inModal(By.css(".picker select"))).sendKeys("březen");
  await (await inModal(By.xpath(".//div[contains(@class,'picker')]//button[contains(@class,'day') and normalize-space(.)='12']"))).click();
  await gone(By.css(".picker"));
  assert.equal(await date.getAttribute("value"), "12.3.1523");
  // 12. 3. 1523 (gregoriánsky počítáno) bylo pondělí
  await inModal(By.xpath(".//span[contains(@class,'weekday') and normalize-space(.)='pondělí']"));

  // Escape zavře jen kalendář, formulář zůstane otevřený
  await (await inModal(By.css("button.date-pick"))).click();
  await el(By.css(".picker"));
  await (await el(By.css(".picker select"))).sendKeys(Key.ESCAPE);
  await gone(By.css(".picker"));
  await el(By.css("[aria-modal]"));
});
