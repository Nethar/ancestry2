// Časová osa: úsečky životů, historické události v pozadí, vlastní událost, přechod na osobu.
// Data jsou syntetická.
import { test } from "node:test";
import { assert, By, byText, containing, driver, el, gone, inModal, modal, useApp } from "./helpers.mjs";
import { closeModal, familyTree, openTool } from "./search-data.mjs";

useApp();

const svgText = () => driver.executeScript("return document.querySelector('.scroll svg')?.textContent ?? ''");

test("rodokmen se dvěma osobami", async () => {
  await driver.executeScript("localStorage.removeItem('timelineEvents'); localStorage.removeItem('timeline')");
  await familyTree();
});

test("časová osa s historickými událostmi", async () => {
  await openTool("Časová osa…");
  await el(By.css(".scroll svg"));
  assert.equal((await driver.findElements(By.css(".scroll svg g.person"))).length, 2);
  await driver.wait(async () => (await svgText()).includes("1. světová válka"), 5000);

  // vypnutí historických událostí
  const history = await inModal(By.xpath(".//label[contains(., 'historické události')]/input"));
  await history.click();
  await driver.wait(async () => !(await svgText()).includes("1. světová válka"), 5000);
  await history.click();
  await driver.wait(async () => (await svgText()).includes("1. světová válka"), 5000);

  // vlastní událost
  await (await inModal(byText("Události…", "button"))).click();
  await driver.wait(async () => (await driver.findElements(By.css("[aria-modal]"))).length === 2, 5000);
  const top = async (by) => {
    const dialogs = await driver.findElements(By.css("[aria-modal]"));
    return dialogs[dialogs.length - 1].findElement(by);
  };
  await (await top(byText("+ Přidat událost", "button"))).click();
  await (await top(By.css('input[aria-label="Název"]'))).sendKeys("Stavba nádraží");
  const from = await top(By.css('input[aria-label="Od"]'));
  await from.sendKeys("1925");
  await (await top(By.css('input[aria-label="Do"]'))).click();
  await (await top(byText("Hotovo", "button"))).click();
  await driver.wait(async () => (await driver.findElements(By.css("[aria-modal]"))).length === 1, 5000);
  await driver.wait(async () => (await svgText()).includes("Stavba nádraží"), 5000);

  // klik na řádek osoby přejde na ni
  await driver.executeScript(
    "[...document.querySelectorAll('.scroll g.person')].find((g) => g.textContent.includes('Josef'))" +
      ".dispatchEvent(new MouseEvent('click', { bubbles: true }))",
  );
  await gone(By.css("[aria-modal]"));
  await el(containing("Josef Testovací", "h1"));
});

test("okno si pamatuje vlastní události", async () => {
  await openTool("Časová osa…");
  await driver.wait(async () => (await svgText()).includes("Stavba nádraží"), 5000);
  await modal();
  await closeModal();
});
