// Přehrávání zvuku a videa vložených k osobě přímo v okně souboru.
// Systémový dialog pro výběr souboru nejde ovládat, cesta se podstrčí přes window.
import { test } from "node:test";
import { mkdtempSync, writeFileSync } from "node:fs";
import os from "node:os";
import path from "node:path";
import { assert, By, byText, click, containing, driver, el, gone, inModal, modal, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

/** Půl sekundy tónu 440 Hz jako WAV (syntetická data). */
function wav() {
  const rate = 8000;
  const n = rate / 2;
  const buf = Buffer.alloc(44 + n * 2);
  buf.write("RIFF", 0);
  buf.writeUInt32LE(36 + n * 2, 4);
  buf.write("WAVEfmt ", 8);
  buf.writeUInt32LE(16, 16);
  buf.writeUInt16LE(1, 20);
  buf.writeUInt16LE(1, 22);
  buf.writeUInt32LE(rate, 24);
  buf.writeUInt32LE(rate * 2, 28);
  buf.writeUInt16LE(2, 32);
  buf.writeUInt16LE(16, 34);
  buf.write("data", 36);
  buf.writeUInt32LE(n * 2, 40);
  for (let i = 0; i < n; i++) buf.writeInt16LE(Math.round(8000 * Math.sin((2 * Math.PI * 440 * i) / rate)), 44 + i * 2);
  return buf;
}

const dir = mkdtempSync(path.join(os.tmpdir(), "atavia-e2e-playback-"));
const sound = path.join(dir, "vzpominka babicky.wav");
writeFileSync(sound, wav());

test("zvuk vložený k osobě jde přehrát v okně souboru", async () => {
  await newTreeWithPerson();
  await driver.executeScript("window.__mediaPick = arguments[0]", [sound]);
  await click(byText("+ Vložit…", "button"));
  await modal();
  await (await inModal(By.xpath(".//button[normalize-space(.)='Vložit']"))).click();
  await gone(By.css("[aria-modal]"));
  await el(containing("🔊"));
  await click(containing("vzpominka babicky", "button"));
  await modal();
  await el(By.css("[aria-modal] .player"));
  // okno načte nahrávku z rodokmenu a zjistí její délku, nebo řekne, že soubor neumí
  const state = await driver.wait(
    () =>
      driver.executeScript(
        "const a = document.querySelector('[aria-modal] audio'); if (!a) return document.querySelector('[aria-modal] .player') ? null : 'error'; return a.duration > 0 ? 'ok' : a.error ? 'error' : null;",
      ),
    10000,
  ).catch(() => "error");
  // WebView2 (Windows) WAV přehraje vždy; na Linuxu záleží na nainstalovaných kodecích GStreamer
  if (process.platform === "win32") assert.equal(state, "ok", "WAV se má přehrát");
  if (state === "ok") {
    const d = await driver.executeScript("return document.querySelector('[aria-modal] audio').duration");
    assert.ok(Math.abs(d - 0.5) < 0.1, `délka ${d}`);
  } else {
    await el(containing("program sám nepřehraje"));
  }
  console.log(`# přehrávání WAV: ${state}`);
  await (await inModal(byText("Zavřít", "button"))).click();
  await gone(By.css("[aria-modal]"));
});
