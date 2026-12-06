// Tests for check-docs.mjs: each rule on a small package written to a temporary directory.

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { checkPackage } from "./check-docs.mjs";

const DOC = "/** Does one thing. */\n";

/** Writes `files` (name to source) to a new directory and returns the check's result for it. */
function check(files) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "check-docs-"));
  try {
    for (const [name, source] of Object.entries(files)) fs.writeFileSync(path.join(dir, name), source);
    return checkPackage(dir);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

/** A report line with the padding after its status collapsed to one space. */
const plain = entry => entry.replace(/ +(?=\.\/)/, " ");

/** The report line for `file` and `name`. */
function line(result, file, name) {
  return result.lines.map(plain).find(entry => entry.endsWith(` ./${file} ${name}`));
}

test("the web UI package documents every export", () => {
  const result = checkPackage(path.join(path.dirname(fileURLToPath(import.meta.url)), ".."));
  assert.equal(result.problems, 0, result.lines.join("\n"));
  assert.match(result.lines.at(-1), /^1[0-9] exported symbols, 0 problems$/);
});

test("each kind of declared export needs a block before it", () => {
  const kinds = {
    "function f() {}": "f",
    "async function g() {}": "g",
    "function* h() {}": "h",
    "class K {}": "K",
    "const c = 1;": "c",
    "let l = 1;": "l",
    "var v = 1;": "v",
    "default function () {}": "default",
  };
  for (const [declaration, name] of Object.entries(kinds)) {
    const bare = check({ "a.js": `export ${declaration}\n` });
    assert.equal(line(bare, "a.js", name), `UNDOCUMENTED ./a.js ${name}`, declaration);
    assert.equal(bare.problems, 1, declaration);
    const documented = check({ "a.js": `${DOC}export ${declaration}\n` });
    assert.equal(line(documented, "a.js", name), `documented ./a.js ${name}`, declaration);
    assert.equal(documented.problems, 0, declaration);
  }
});

test("only a JSDoc block that is the last thing before the export counts", () => {
  const cases = {
    "/* Not JSDoc. */\nexport function f() {}\n": false,
    "// A line comment.\nexport function f() {}\n": false,
    "/** Its own words. */\n// A note in between.\nexport function f() {}\n": false,
    "/** About something else. */\nconst x = 1;\nexport function f() {}\n": false,
    "/***/\nexport function f() {}\n": false,
    "/**\n *\n */\nexport function f() {}\n": false,
    "/** Its own words. */\n\nexport function f() {}\n": true,
    "/**\n * @returns {number} One.\n */\nexport function f() {}\n": true,
  };
  for (const [source, expected] of Object.entries(cases)) {
    assert.equal(check({ "a.js": source }).problems, expected ? 0 : 1, source);
  }
});

test("a block that only declares a type does not document the export after it", () => {
  const typedef = "/**\n * @typedef {object} Item\n * @property {string} id Stable id.\n */\n";
  assert.equal(check({ "a.js": `${typedef}export function f() {}\n` }).problems, 1);
  assert.equal(check({ "a.js": `${typedef}\n${DOC}export function f() {}\n` }).problems, 0);
  assert.equal(check({ "a.js": "/** @callback Done */\nexport const done = () => {};\n" }).problems, 1);
});

test("an export inside a comment is not an export", () => {
  const result = check({ "a.js": "/*\nexport function retired() {}\n*/\nconst x = 1;\n" });
  assert.equal(result.problems, 0);
  assert.equal(plain(result.lines[0]), "no exports ./a.js");
});

test("a local export list is checked at each declaration", () => {
  const source = `${DOC}function kept() {}\nfunction bare() {}\nexport { kept, bare as renamed };\n`;
  const result = check({ "a.js": source });
  assert.equal(line(result, "a.js", "kept"), "documented ./a.js kept");
  assert.equal(line(result, "a.js", "renamed"), "UNDOCUMENTED ./a.js renamed");
  assert.equal(result.problems, 1);
  assert.equal(line(check({ "a.js": "export { ghost };\n" }), "a.js", "ghost"), "UNRESOLVED ./a.js ghost");
});

test("a re-export is checked in the module it names", () => {
  const ok = check({ "b.js": `${DOC}export function kept() {}\n`, "a.js": 'export { kept as shown } from "./b.js";\n' });
  assert.equal(line(ok, "a.js", "shown (kept)"), "re-export ./a.js shown (kept)");
  assert.equal(ok.problems, 0);
  const base = { "b.js": `${DOC}export function kept() {}\nexport function bare() {}\n` };
  const bare = check({ ...base, "a.js": 'export { bare } from "./b.js";\n' });
  assert.equal(line(bare, "a.js", "bare"), "UNDOCUMENTED ./a.js bare");
  assert.equal(line(bare, "b.js", "bare"), "UNDOCUMENTED ./b.js bare");
  assert.equal(bare.problems, 2);
  const missing = check({ ...base, "a.js": 'export { gone } from "./b.js";\nexport * from "./c.js";\n' });
  assert.equal(line(missing, "a.js", "gone from ./b.js"), "UNRESOLVED ./a.js gone from ./b.js");
  assert.equal(line(missing, "a.js", "* from ./c.js"), "UNRESOLVED ./a.js * from ./c.js");
  assert.equal(missing.problems, 3, "the two unresolved re-exports and b.js's own undocumented function");
});

test("a statement the check cannot attribute to one block is refused", () => {
  assert.equal(check({ "a.js": `${DOC}export const a = 1, b = 2;\n` }).problems, 1);
  assert.equal(check({ "a.js": `${DOC}export const { a, b } = source;\n` }).problems, 1);
  const oneName = `${DOC}export const list = Object.freeze([\n  ["a", "A"], ["b", "B"],\n]);\n`;
  assert.equal(check({ "a.js": oneName }).problems, 0);
});

test("the command exits 1 and names the export when one is undocumented", async () => {
  const { spawnSync } = await import("node:child_process");
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "check-docs-"));
  try {
    fs.writeFileSync(path.join(dir, "a.js"), "export function bare() {}\n");
    const script = path.join(path.dirname(fileURLToPath(import.meta.url)), "check-docs.mjs");
    const run = spawnSync(process.execPath, [script, dir], { encoding: "utf8" });
    assert.equal(run.status, 1);
    assert.match(run.stdout, /^UNDOCUMENTED +\.\/a\.js bare$/m);
    assert.match(run.stdout, /^1 exported symbols, 1 problem$/m);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});
