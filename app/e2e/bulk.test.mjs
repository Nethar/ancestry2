// Hromadné mazání s výběrem příbuzných a návrat tlačítkem Zpět; nový rodokmen z vybraných osob.
import { test } from "node:test";
import { By, byText, click, containing, el, gone, inModal, useApp } from "./helpers.mjs";
import { familyTree, openTool } from "./search-data.mjs";

useApp();

test("hromadné mazání a Zpět", async () => {
  await familyTree();
  await click(containing("Testovací Jan", "button"));
  await openTool("Hromadné mazání…");
  // vybraná je osoba z hlavního okna, přidají se předci
  await el(containing("Vybráno: 1 z 2"));
  await (await inModal(byText("předky", "button"))).click();
  await el(containing("Vybráno: 2 z 2"));
  await (await inModal(byText("Smazat vybrané (2)", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("0 z 0 osob"));
  // bez dotazu; vrátit jde i z oznámení dole
  await click(By.xpath("//div[contains(@class,'toast')]//button[normalize-space(.)='Zpět']"));
  await el(containing("2 z 2 osob"));
});

test("nový rodokmen z vybraných osob", async () => {
  await click(containing("Testovací Josef", "button"));
  await openTool("Nový rodokmen z vybraných osob…", "Soubor");
  await el(containing("Vybráno: 1 z 2"));
  await (await inModal(byText("Vytvořit nový rodokmen (1)", "button"))).click();
  // otevřený rodokmen není uložený: potvrzení přímo v okně
  await (await inModal(byText("Pokračovat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("1 z 1 osob"));
  await el(containing("– výběr"));
  await el(containing("Josef Testovací", "h1"));
});
