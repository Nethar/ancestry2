// Kontrola celého rodokmenu: seznam rozporů a přechod na osobu.
import { test } from "node:test";
import { By, containing, el, gone, inModal, useApp } from "./helpers.mjs";
import { familyTree, openTool } from "./search-data.mjs";

useApp();

test("kontrola rodokmenu najde otce mladšího než syn", async () => {
  await familyTree();
  await openTool("Kontrola rodokmenu…");
  await el(containing("Otec Josef Testovací se narodil(a) až po narození dítěte."));
  await (await inModal(By.xpath(".//ul[contains(@class,'issues')]//button[contains(., 'Otec Josef')]"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Jan Testovací", "h1"));
});
