// Heslo k rodokmenu: nastavení v nabídce Nástroje, uložení zašifrovaného
// rodokmenu a jeho otevření jen se správným heslem.
import { test } from "node:test";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { assert, byText, click, containing, driver, el, exe, gone, inModal, newTreeWithPerson, By, useApp } from "./helpers.mjs";

const dir = mkdtempSync(path.join(os.tmpdir(), "ancestry-e2e-heslo-"));
const file = path.join(dir, "Tajný rodokmen.ancestry");

useApp();

async function openDialog() {
  await click(byText("Nástroje ▾", "button"));
  await click(byText("Heslo k rodokmenu…", "button"));
  // upozornění, že zapomenuté heslo nejde obnovit
  await el(containing("Zapomenuté heslo nejde nijak obnovit"));
}

async function fill(name, text) {
  const input = await inModal(By.css(`input[name="${name}"]`));
  await input.clear();
  await input.sendKeys(text);
}

test("Nastavení hesla a otevření jen s heslem", async () => {
  await newTreeWithPerson();
  await openDialog();
  await el(containing("zatím heslem chráněný není"));
  await el(containing("heslo se použije při uložení"));

  // nová hesla se musí shodovat
  await fill("new", "rodinné tajemství");
  await fill("repeat", "rodinné tajemstv");
  await (await inModal(byText("Nastavit heslo", "button"))).click();
  await el(containing("Hesla se neshodují."));
  await fill("repeat", "rodinné tajemství");
  await (await inModal(byText("Nastavit heslo", "button"))).click();
  await gone(By.css("[aria-modal]"));

  // uložení (místo dialogu pro výběr souboru přímo příkazem programu)
  await driver.executeAsyncScript(
    "const done = arguments[arguments.length - 1];" +
      "window.__TAURI_INTERNALS__.invoke('save_tree_as', { path: arguments[0] }).then(() => done(), (e) => done(e));",
    file,
  );
  assert.ok(existsSync(file));
  // soubor je zašifrovaný: bez hlavičky SQLite a bez čitelných jmen
  const bytes = readFileSync(file);
  assert.notEqual(bytes.subarray(0, 15).toString("latin1"), "SQLite format 3");
  assert.equal(bytes.includes(Buffer.from("Testovací")), false);

  // změna hesla vyžaduje současné heslo
  await openDialog();
  await el(containing("Rodokmen je chráněný heslem."));
  await fill("current", "špatně");
  await fill("new", "nové heslo");
  await fill("repeat", "nové heslo");
  await (await inModal(byText("Změnit heslo", "button"))).click();
  await el(containing("Současné heslo není správné."));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));

  // otevření uloženého souboru (jako dvojklikem): program chce heslo; okno se
  // nejdřív načte znovu, aby nevědělo o neuložených změnách (uložilo se mimo něj)
  await driver.navigate().refresh();
  await el(byText("Nový", "button"));
  const second = spawn(exe, [file], { stdio: "ignore" });
  await el(containing("Rodokmen je chráněný heslem.", "span"), 20000);
  const pw = await el(By.css('form.password input[type="password"]'));
  await pw.sendKeys("špatně");
  await click(byText("Otevřít", "button"));
  await el(containing("Heslo není správné."));
  await pw.clear();
  await pw.sendKeys("rodinné tajemství");
  await click(byText("Otevřít", "button"));
  await el(containing("Jan Testovací", "h1"));
  second.kill();
  // Zašifrovaný soubor je teď naposledy otevřený rodokmen; po smazání ho další
  // testy při spuštění neotevírají (jinak by nad oknem zůstala výzva k heslu).
  // Ve Windows ho otevřený program drží zamčený; pak zůstane a nevadí to.
  try {
    rmSync(dir, { recursive: true, force: true });
  } catch (e) {
    if (e.code !== "EBUSY" && e.code !== "EPERM") throw e;
  }
});
