// Test skutečné aplikace přes tauri-driver (WebDriver). Spouští `npm run e2e`.
// Ovládá okno jako uživatel: nový rodokmen, osoby, příbuzní, Zpět/Znovu,
// strom, shrnutí, nastavení a klávesy F9–F12. Vše se syntetickými daty.
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { test, before, after } from "node:test";
import assert from "node:assert/strict";
import { Builder, By, Capabilities, Key, until } from "selenium-webdriver";

const root = path.resolve(import.meta.dirname, "../..");
const exe = path.join(root, "target", "debug", process.platform === "win32" ? "ancestry2.exe" : "ancestry2");
const driverBin = path.join(os.homedir(), ".cargo", "bin", process.platform === "win32" ? "tauri-driver.exe" : "tauri-driver");

let driverProc;
let driver;

const byText = (text, tag = "*") => By.xpath(`//${tag}[normalize-space(.)=${JSON.stringify(text)}]`);
const containing = (text, tag = "*") => By.xpath(`//${tag}[contains(normalize-space(.), ${JSON.stringify(text)})]`);

async function el(locator, timeout = 10000) {
  const e = await driver.wait(until.elementLocated(locator), timeout);
  await driver.wait(until.elementIsVisible(e), timeout);
  return e;
}
async function click(locator) {
  await (await el(locator)).click();
}
async function type(locator, text) {
  const e = await el(locator);
  await e.clear();
  await e.sendKeys(text);
}
async function modal() {
  return el(By.css("[aria-modal]"));
}
async function inModal(locator) {
  return (await modal()).findElement(locator);
}
/** Klik na prvek grafu (SVG); při překrytí vypíše, co je nad ním, a klikne myší na jeho místo. */
async function clickSvg(element) {
  try {
    await element.click();
  } catch (e) {
    if (e.name !== "ElementClickInterceptedError") throw e;
    const over = await driver.executeScript(
      "const r = arguments[0].getBoundingClientRect(); const e = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); return [innerWidth, innerHeight, Math.round(r.x), Math.round(r.y), e?.tagName, e?.getAttribute('class')].join(' ')",
      element,
    );
    console.log("překryto:", over);
    await driver.actions().move({ origin: element }).click().perform();
  }
}
async function gone(locator, timeout = 10000) {
  await driver.wait(async () => (await driver.findElements(locator)).length === 0, timeout);
}

before(async () => {
  assert.ok(existsSync(exe), `chybí sestavená aplikace ${exe} (npm run e2e:build)`);
  // Na Windows potřebuje tauri-driver msedgedriver odpovídající verzi WebView2.
  const args = process.env.NATIVE_DRIVER ? ["--native-driver", process.env.NATIVE_DRIVER] : [];
  driverProc = spawn(process.env.TAURI_DRIVER ?? driverBin, args, { stdio: ["ignore", "inherit", "inherit"] });
  await new Promise((r) => setTimeout(r, 1500));
  const caps = new Capabilities();
  caps.set("tauri:options", { application: exe });
  caps.setBrowserName("wry");
  driver = await new Builder().withCapabilities(caps).usingServer("http://127.0.0.1:4444/").build();
});

after(async () => {
  await driver?.quit().catch(() => {});
  driverProc?.kill();
});

test("nový rodokmen, osoby a příbuzní", async () => {
  await click(byText("Nový", "button"));
  // nový rodokmen hned nabídne první osobu
  await modal();
  await (await inModal(By.css('input[placeholder="Jméno"]'))).sendKeys("Jan");
  await (await inModal(By.css('input[placeholder="Příjmení"]'))).sendKeys("Testovací");
  await (await inModal(By.xpath(".//label[contains(., 'muž')]/input"))).click();
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Jan Testovací", "h1"));

  // otec
  await click(byText("+ Přidat otce", "button"));
  await modal();
  const given = await inModal(By.css('input[placeholder="Jméno"]'));
  await given.sendKeys("Josef");
  const surname = await inModal(By.css('input[placeholder="Příjmení"]'));
  assert.equal(await surname.getAttribute("value"), "Testovací", "příjmení otce se předvyplní");
  await (await inModal(byText("Přidat", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("Josef Testovací"));

  // seznam vlevo má dvě osoby
  await el(containing("2 z 2 osob"));
});

test("Zpět a Znovu", async () => {
  await click(By.css('button[title^="Zpět:"]'));
  await el(containing("1 z 1 osob"));
  await click(By.css('button[title^="Znovu:"]'));
  await el(containing("2 z 2 osob"));
});

test("shrnutí osoby", async () => {
  await click(containing("Testovací Jan", "button"));
  await click(byText("Shrnutí", "button"));
  const area = await inModal(By.css("textarea"));
  await driver.wait(async () => (await area.getAttribute("value")).includes("otec: Josef Testovací"), 5000);
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});

test("strom", async () => {
  await click(byText("Strom", "button"));
  await driver.wait(async () => (await driver.findElements(By.css("svg g.node"))).length >= 2, 10000);
  await click(byText("Rozrod", "button"));
  await click(byText("Příbuzenstvo", "button"));
  await driver.wait(async () => (await driver.findElements(By.css("svg g.node"))).length >= 2, 10000);
  await click(byText("Karta osoby", "button"));
});

test("uložené zobrazení", async () => {
  await click(byText("Strom", "button"));
  await driver.wait(async () => (await driver.findElements(By.css("svg g.node"))).length >= 2, 10000);
  await click(byText("Uložit jako zobrazení", "button"));
  // otevře se záložka Zobrazení s oběma osobami
  await el(byText("+ Komentář…", "button"));
  await driver.wait(async () => (await driver.findElements(By.css("svg g.node"))).length === 2, 10000);
  const edges = await driver.findElements(By.css("svg path.edge"));
  assert.ok(edges.length >= 1, "spojnice otec – syn");

  // komentář
  await click(byText("+ Komentář…", "button"));
  await (await inModal(By.css("textarea"))).sendKeys("Testovací poznámka");
  await (await inModal(byText("Uložit", "button"))).click();
  await gone(By.css("[aria-modal]"));
  await driver.wait(async () => (await driver.findElements(By.css("svg g.comment"))).length === 1, 10000);

  // vybraný box jde posunout šipkami, posun se uloží a jde vrátit
  const nodeAt = async () => (await driver.findElements(By.css("svg g.node")))[0];
  await gone(By.css(".toast"));
  await click(byText("Celé zobrazení", "button"));
  const before = await (await nodeAt()).getAttribute("transform");
  await clickSvg(await (await nodeAt()).findElement(By.css("rect.box")));
  await driver.wait(async () => (await driver.findElements(By.css("svg g.node.selected"))).length === 1, 5000);
  await driver.findElement(By.css("body")).sendKeys(Key.SHIFT, Key.ARROW_RIGHT, Key.NULL);
  await driver.wait(async () => (await (await nodeAt()).getAttribute("transform")) !== before, 5000);
  // posun šipkami se uloží chvíli po posledním stisku
  await new Promise((r) => setTimeout(r, 1000));
  await click(By.css('button[title^="Zpět:"]'));
  await driver.wait(async () => (await (await nodeAt()).getAttribute("transform")) === before, 5000);

  // odebrání vybraného boxu ze zobrazení
  await clickSvg(await (await nodeAt()).findElement(By.css("rect.box")));
  await click(byText("Odebrat", "button"));
  await driver.wait(async () => (await driver.findElements(By.css("svg g.node"))).length === 1, 5000);
  await click(byText("Karta osoby", "button"));
  await el(containing("2 z 2 osob"));
});

test("nastavení a klávesa F9", async () => {
  await click(By.css('button[title="Nastavení"]'));
  await type(By.id("snippet-F9"), "farnost Testov");
  await (await inModal(byText("Uložit", "button"))).click();
  await gone(By.css("[aria-modal]"));
  const search = await el(By.css("input.search"));
  await search.click();
  await search.sendKeys(Key.F9);
  assert.equal(await search.getAttribute("value"), "farnost Testov");
  // smazání psaním, aby se hledání v seznamu opravdu vyprázdnilo
  await search.sendKeys(Key.chord(Key.CONTROL, "a"), Key.BACK_SPACE);
  await el(containing("2 z 2 osob"));
});

test("příbuzní a vztah mezi osobami", async () => {
  await click(byText("Karta osoby", "button"));
  await click(containing("Testovací Jan", "button"));
  await click(byText("Příbuzní a vztahy", "button"));
  await (await inModal(By.xpath(".//option[normalize-space(.)='Rodiče']"))).click();
  await el(containing("Nalezeno: 1"));
  await (await inModal(byText("Vztah k jiné osobě", "button"))).click();
  await (await inModal(By.xpath(".//li/button[contains(normalize-space(.), 'Testovací Josef')]"))).click();
  await el(containing("je otec"));
  await el(containing("je syn"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});

test("historie změn", async () => {
  await click(byText("Historie", "button"));
  await el(containing("Přidání osoby Jan Testovací"));
  await (await inModal(containing("Stav při otevření", "button"))).click();
  await el(containing("z 0 osob"));
  // poslední vrácený krok vrátí vše
  const buttons = await (await modal()).findElements(By.css("button.undone"));
  assert.equal(buttons.length, 5, "2 osoby, nové zobrazení, komentář, odebrání boxu");
  await buttons[buttons.length - 1].click();
  await el(containing("z 2 osob"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});

test("historie změn", async () => {
  await click(byText("Historie", "button"));
  await el(containing("Přidání osoby Jan Testovací"));
  await (await inModal(containing("Stav při otevření", "button"))).click();
  await el(containing("z 0 osob"));
  // poslední vrácený krok vrátí vše
  const buttons = await (await modal()).findElements(By.css("button.undone"));
  assert.equal(buttons.length, 5, "2 osoby, nové zobrazení, komentář, odebrání boxu");
  await buttons[buttons.length - 1].click();
  await el(containing("z 2 osob"));
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});

// Až na konci: po kliknutí pravým tlačítkem WebKitWebDriver dál posílá stisk jako pravé tlačítko.
test("vlastní nabídka na pravém tlačítku", async () => {
  await click(byText("Strom", "button"));
  await driver.wait(async () => (await driver.findElements(By.css("svg g.node"))).length >= 2, 10000);
  // vlastní nabídka na pravém tlačítku místo systémové
  await driver.actions().contextClick(await driver.findElement(By.css("svg g.node rect.box"))).perform();
  await el(byText("Otevřít kartu osoby", "button"));
  await driver.actions().sendKeys(Key.ESCAPE).perform();
  await gone(By.css("[role=menu]"));
});
