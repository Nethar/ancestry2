// Karta osoby: tři hlavní tlačítka a nabídka „⋯ Další“ (i na pravém tlačítku na jménu).
import { test } from "node:test";
import { assert, By, byText, click, driver, el, gone, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

const items = async () => Promise.all((await driver.findElements(By.css('[role="menu"] button[role="menuitem"]'))).map((b) => b.getText()));

test("karta má Strom, Příbuzní a vztahy, Životopis a nabídku Další", async () => {
  await newTreeWithPerson();
  for (const label of ["Příbuzní a vztahy", "Životopis", "Další"]) await el(byText(label, "button"));
  // Shrnutí a smazání jsou v nabídce, ne na kartě
  assert.equal((await driver.findElements(By.xpath("//section//button[normalize-space(.)='Shrnutí']"))).length, 0);

  await click(By.css("button.more[aria-haspopup='menu']"));
  const list = await items();
  assert.ok(list.includes("Shrnutí"), list.join(", "));
  assert.equal(list.at(-1), "Smazat osobu");
  await driver.actions().sendKeys("\uE00C").perform();
  await gone(By.css('[role="menu"] button[role="menuitem"]'));

  // pravé tlačítko na jménu otevře stejnou nabídku
  await driver.actions().contextClick(await el(By.css("section.person h1"))).perform();
  assert.deepEqual(await items(), list);
  await driver.actions().sendKeys("\uE00C").perform();

  // Strom přepne na strom od osoby
  const cardTree = await el(By.xpath("//section[contains(@class,'person')]//button[normalize-space(.)='Strom']"));
  await cardTree.click();
  await driver.wait(async () => (await driver.findElements(By.css("svg g.node"))).length >= 1, 10000);
});
