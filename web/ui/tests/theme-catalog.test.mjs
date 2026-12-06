// Tests for the theme catalog's exported lists.

import assert from "node:assert/strict";
import fs from "node:fs";
import { test } from "node:test";

import { themeIds, themes } from "../theme-catalog.js";

test("themeIds lists every catalog theme once, in menu order", () => {
  assert.deepEqual(themeIds, themes.map(([id]) => id));
  assert.equal(new Set(themeIds).size, themeIds.length, `a theme id is listed twice: ${themeIds.join(", ")}`);
  assert.equal(themeIds[0], "graphite");
});

test("the head script accepts every catalog theme", () => {
  // The blocking head script cannot import the catalog, so it keeps its own copy of the ids.
  const script = fs.readFileSync(new URL("../theme-bootstrap.js", import.meta.url), "utf8");
  const list = /const themes = (\[[^\]]*\]);/.exec(script);
  assert.ok(list, "theme-bootstrap.js has no `const themes = [...]` list");
  assert.deepEqual(JSON.parse(list[1]), themeIds);
});
