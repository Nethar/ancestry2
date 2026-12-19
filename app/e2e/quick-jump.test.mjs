// Rychlý skok (Ctrl+K): najde osobu i funkci, Enter otevře, naposledy otevřené bez psaní.
import { test } from "node:test";
import { By, byText, click, driver, el, gone, Key, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

async function openJump() {
  await driver.actions().keyDown(Key.CONTROL).sendKeys("k").keyUp(Key.CONTROL).perform();
  return el(By.css('[role="dialog"] input[placeholder="Najít osobu nebo funkci…"]'));
}
const rows = () => driver.executeScript("return [...document.querySelectorAll('[role=option] .label')].map((r) => r.textContent.trim())");

test("rychlý skok najde osobu i funkci", async () => {
  await newTreeWithPerson();
  await click(byText("Strom", "button"));

  let box = await openJump();
  await box.sendKeys("testovací j");
  await driver.wait(async () => (await rows()).includes("Jan Testovací"), 5000);
  await box.sendKeys(Key.ENTER);
  await gone(By.css('[role="option"]'));
  // karta osoby
  await el(By.xpath("//h1[contains(., 'Jan Testovací')]"));

  box = await openJump();
  // bez psaní ukáže naposledy otevřené
  await driver.wait(async () => (await rows()).includes("Jan Testovací"), 5000);
  await box.sendKeys("statist");
  await driver.wait(async () => (await rows()).some((r) => r.startsWith("Statistika")), 5000);
  await box.sendKeys(Key.ENTER);
  await modal();
  await driver.actions().sendKeys(Key.ESCAPE).perform();
  await gone(By.css("[aria-modal]"));
});
