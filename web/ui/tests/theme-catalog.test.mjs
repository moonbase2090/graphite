// Tests for the theme catalog's exported lists.

import assert from "node:assert/strict";
import { test } from "node:test";

import { themeIds, themes } from "../theme-catalog.js";

test("themeIds lists every catalog theme once, in menu order", () => {
  assert.deepEqual(themeIds, themes.map(([id]) => id));
  assert.equal(new Set(themeIds).size, themeIds.length, `a theme id is listed twice: ${themeIds.join(", ")}`);
  assert.equal(themeIds[0], "graphite");
});
