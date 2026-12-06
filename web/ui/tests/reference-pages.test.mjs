// Tests that the reference pages in web/ui/docs match the code, and that the page check catches each kind of drift.

import assert from "node:assert/strict";
import { test } from "node:test";

import { checkPages, readPages } from "./check-pages.mjs";

test("every reference page matches the code", () => {
  assert.deepEqual(checkPages(), []);
});

/** Applies `change` to one page of a copy of the real pages and returns the problems the check reports. */
function broken(file, change) {
  const pages = readPages();
  const before = pages.get(file);
  const after = change(before);
  assert.notEqual(after, before, `the change to ${file} did nothing`);
  pages.set(file, after);
  return checkPages(pages);
}

const replace = (from, to) => text => {
  assert.ok(text.includes(from), `missing: ${from}`);
  return text.replace(from, to);
};

const cases = [
  ["a deleted section", "button.md", replace("## Layout\n", "## Layout notes\n"), /sections are/],
  ["swapped sections", "field.md", text => text.replace("## When to use", "## TEMP").replace("## Quick start", "## When to use").replace("## TEMP", "## Quick start"), /sections are/],
  ["a missing Facts row", "icon.md", replace("| Dioxus | `Icon` |\n", ""), /Facts rows are/],
  ["an Export that the Source does not export", "button.md", replace("| Export | `button` |", "| Export | `button`, `buttonGroup` |"), /`buttonGroup` is not an export/],
  ["a Source path that does not exist", "icon.md", replace("| Source | `web/ui/icon.js` |", "| Source | `web/ui/icons.js` |"), /Source `web\/ui\/icons.js` does not exist/],
  ["a parameter with no Options row", "confirm-dialog.md", replace("| `cancelLabel` | `\"Cancel\"` | Label of the cancel button. |\n", ""), /no row for `cancelLabel`/],
  ["a wrong default", "theme-menu.md", replace("| `fallbackTheme` | `\"indigo\"` |", "| `fallbackTheme` | `\"graphite\"` |"), /`fallbackTheme` default should be "indigo"/],
  ["a required option not marked required", "field.md", replace("| `control` | required |", "| `control` | none |"), /`control` should say required/],
  ["a typedef property not named", "side-rail.md", text => text.replaceAll("`href`", "href"), /`href` of `NavigationItem`/],
  ["a token not named", "room-list.md", text => text.replaceAll("`--gr-surface-raised`", "the raised surface"), /does not name `--gr-surface-raised`/],
  ["a class the source sets but the page omits", "field.md", replace("`.gr-field-error` |", "|"), /does not name `.gr-field-error`/],
  ["a class the source does not set", "icon.md", replace("| Classes | `.gr-icon` |", "| Classes | `.gr-icon`, `.gr-icon-large` |"), /`.gr-icon-large`, which the source does not set/],
  ["a Dioxus component that does not exist", "button.md", replace("| Dioxus | `Button` |", "| Dioxus | `PrimaryButton` |"), /is not in graphite-dioxus/],
  ["a Verified by check that does not exist", "side-rail.md", replace("`agent: side rail`\n- ", "`agent: side bar`\n- "), /`agent: side bar` is not in/],
  ["a Limits row with no check and no gap mark", "icon.md", replace("| no test yet |", "| |"), /names no check and does not say no test yet/],
  ["a Limits row naming a check Verified by does not list", "button.md", replace("| A click | `action` runs once with the event. | `agent: button` |", "| A click | `action` runs once with the event. | `agent: field` |"), /names `agent: field`, which Verified by does not list/],
  ["a Quick start import the package does not export", "room-list.md", replace("import { roomList }", "import { roomList, roomTree }"), /imports `roomTree`/],
  ["a Quick start import outside the package", "button.md", replace("from \"@moonbase2090/graphite-ui\"", "from \"./button.js\""), /not a package entry/],
  ["a dead link", "theme-menu.md", replace("[Theming reference](theming.md)", "[Theming reference](themes.md)"), /link themes.md does not resolve/],
  ["a repository path that does not exist", "field.md", replace("Field markup.", "Field markup, and `web/ui/field.css`."), /path `web\/ui\/field.css` does not exist/],
  ["a ticket name", "icon.md", replace("It has no states.", "It has no states (AB-12)."), /names a ticket: AB-12/],
  ["a banned word", "side-rail.md", replace("The rail adds no listener.", "The rail simply adds no listener."), /uses "simply"/],
  ["a Checked at newer than the package", "icon.md", replace("| Checked at | 0.1.8 |", "| Checked at | 9.0.0 |"), /newer than the package/],
  ["a page missing from the index", "index.md", replace("| [Icon](icon.md) | A decorative inline SVG icon. |\n", ""), /icon.md: is not listed in index.md/],
  ["a theme missing from the Themes table", "theming.md", replace("| `mono-sand` | Sand |", "| `mono-sands` | Sand |"), /Themes has no row for `mono-sand`/],
  ["a theme name that differs from the catalog", "theming.md", replace("| `comp-coral` | Mint Coral |", "| `comp-coral` | Coral |"), /name is "Coral"/],
  ["a token missing from the Tokens table", "theming.md", replace("| `--gr-gap` | 8px gap between parts. |\n", ""), /Tokens does not name `--gr-gap`/],
  ["a head script attribute with the wrong default", "theming.md", replace("| `data-fallback-theme` | `\"indigo\"` |", "| `data-fallback-theme` | `\"graphite\"` |"), /`data-fallback-theme` default should be "indigo"/],
];

for (const [name, file, change, expected] of cases) {
  test(`the page check rejects ${name}`, () => {
    const problems = broken(file, change);
    assert.ok(problems.some(problem => expected.test(problem)), `expected ${expected} in:\n${problems.join("\n")}`);
  });
}

test("the page check rejects an export with no page", () => {
  const pages = readPages();
  pages.delete("icon.md");
  pages.set("index.md", pages.get("index.md").replace("| [Icon](icon.md) | A decorative inline SVG icon. |\n", ""));
  assert.ok(checkPages(pages).some(problem => /export `icon` of web\/ui\/icon.js has no reference page/.test(problem)));
});
