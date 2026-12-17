// Druhy stromů a jejich vzhled: Rodina, strom na šířku, šikmé spojnice.
import { test } from "node:test";
import { assert, By, byText, click, driver, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

const nodes = async () => (await driver.findElements(By.css("svg g.node"))).length;

/** Přidá k zobrazené osobě příbuzného tlačítkem na kartě. */
async function addRelative(button, given, sex) {
  await click(byText(button, "button"));
  await modal();
  await (await inModal(By.css('input[placeholder="Jméno"]'))).sendKeys(given);
  if (sex) await (await inModal(By.xpath(`.//label[contains(., '${sex}')]/input`))).click();
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
}

test("strom Rodina, na šířku a se šikmými spojnicemi", async () => {
  await newTreeWithPerson();
  await addRelative("+ Přidat otce", "Josef");
  await addRelative("+ Přidat partnera", "Eva");
  await el(byText("Strom", "button"));

  await click(byText("Strom", "button"));
  await click(byText("Rodina", "button"));
  // Jan, otec Josef a partnerka Eva
  await driver.wait(async () => (await nodes()) === 3, 10000);

  const before = await (await driver.findElements(By.css("svg path.edge")))[0].getAttribute("d");
  await click(byText("Na šířku", "button"));
  await driver.wait(async () => (await (await driver.findElements(By.css("svg path.edge")))[0].getAttribute("d")) !== before, 5000);
  assert.equal(await nodes(), 3);

  const select = await el(By.xpath("//label[contains(., 'Spojnice')]/select"));
  await select.sendKeys("šikmé");
  await click(byText("Vývod", "button"));
  await driver.wait(async () => (await nodes()) === 2, 10000);
  await click(byText("Na výšku", "button"));
  await click(byText("Příbuzenstvo", "button"));
  await driver.wait(async () => (await nodes()) === 3, 10000);
});
