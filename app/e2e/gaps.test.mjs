// Co mi v rodokmenu chybí (nabídka Přehledy, přehled v levém sloupci).
import { test } from "node:test";
import { byText, containing, el, menu, newTreeWithPerson, useApp } from "./helpers.mjs";

useApp();

test("co mi chybí pro vybranou osobu", async () => {
  await newTreeWithPerson();
  await menu("Přehledy", "Co mi chybí");
  await el(containing("Předkové osoby Jan Testovací: 0 známých"));
  await el(containing("0 / 2"));
  // osobě bez rodičů chybí oba
  await el(containing("chybí otec i matka"));
  await el(containing("Doplňte datum a místo narození"));
});
