// Přidávání příbuzných přímo ve stromu: místo pro rodiče, „+“ u partnera a dítěte, krok Zpět.
import { test } from "node:test";
import { By, byText, click, clickSvg, driver, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

const nodes = async () => (await driver.findElements(By.css("svg g.node"))).length;

/** Klikne na „+“ ve stromu a vyplní jméno nové osoby. */
async function add(kind, given) {
  await clickSvg(await el(By.css(`svg g[data-add="${kind}"] rect, svg g[data-add="${kind}"] circle`)));
  await modal();
  await (await inModal(By.css('input[placeholder="Jméno"]'))).sendKeys(given);
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
}

test("rodič, partner a dítě se přidají přímo ve stromu", async () => {
  await newTreeWithPerson();
  await click(byText("Strom", "button"));
  await click(byText("Příbuzenstvo", "button"));
  await driver.wait(async () => (await nodes()) === 1, 10000);

  await add("parent", "Josef");
  await driver.wait(async () => (await nodes()) === 2, 10000);
  // otec má příjmení po synovi
  await el(By.xpath("//*[name()='g'][contains(@class,'node')][contains(., 'Josef')][contains(., 'Testovací')]"));
  // osoba už rodiče má: místo pro rodiče zmizí
  await gone(By.css('svg g[data-add="parent"]'));

  await add("partner", "Eva");
  await driver.wait(async () => (await nodes()) === 3, 10000);
  await add("child", "Petr");
  await driver.wait(async () => (await nodes()) === 4, 10000);

  // každé přidání je jeden krok Zpět
  await click(By.css('button[title^="Zpět:"]'));
  await driver.wait(async () => (await nodes()) === 3, 10000);
});
