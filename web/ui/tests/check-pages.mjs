// Checks the reference pages in web/ui/docs against the code, as web/ui/docs/STANDARD.md describes.
// Run it with `node web/ui/tests/check-pages.mjs`; reference-pages.test.mjs runs it and its self-test.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { readModule } from "./check-docs.mjs";

export const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../../..");
const uiDir = path.join(repoRoot, "web/ui");
export const docsDir = path.join(uiDir, "docs");
const docsPath = "web/ui/docs";

export const COMPONENT_SECTIONS = [
  "Facts", "When to use", "Quick start", "Options", "Appearance and states", "Layout",
  "Input and events", "Named control and agent", "Limits and edge cases", "Related", "Verified by",
];
export const COMPONENT_FACTS = [
  "Export", "Import", "Source", "Markup", "Classes", "Role", "Agent actions", "State", "Dioxus", "Checked at",
];
export const THEMING_SECTIONS = [
  "Facts", "Quick start", "Themes", "Choosing a theme", "Options", "Tokens", "Limits and edge cases", "Related", "Verified by",
];
export const THEMING_FACTS = ["Export", "Import", "Source", "Checked at"];
const NOT_PAGES = new Set(["index.md", "STANDARD.md"]);
const PACKAGE = "@moonbase2090/graphite-ui";

const read = file => fs.readFileSync(path.join(repoRoot, file), "utf8");
const exists = file => fs.existsSync(path.join(repoRoot, file));
const ticks = text => [...text.matchAll(/`([^`\n]+)`/g)].map(match => match[1]);
const escape = text => text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** The pages as a map of file name to text, read from web/ui/docs. */
export function readPages() {
  return new Map(fs.readdirSync(docsDir).filter(file => file.endsWith(".md")).sort()
    .map(file => [file, fs.readFileSync(path.join(docsDir, file), "utf8")]));
}

/** Title, summary line and `##` sections of a page, in order. */
export function parsePage(text) {
  const lines = text.split("\n");
  const title = /^# (.+)$/.exec(lines[0] ?? "")?.[1] ?? null;
  const summary = lines.slice(1).find(line => line.trim()) ?? "";
  const sections = [];
  let inFence = false;
  for (const line of lines) {
    if (line.startsWith("```")) inFence = !inFence;
    const heading = !inFence && /^## (.+)$/.exec(line);
    if (heading) sections.push({ heading: heading[1], body: "" });
    else if (sections.length) sections[sections.length - 1].body += `${line}\n`;
  }
  return { title, summary, sections };
}

/** The rows of the first table in `body`, header and divider left out, cells trimmed. */
export function tableRows(body) {
  const rows = [];
  for (const line of body.split("\n")) {
    if (!line.startsWith("|")) { if (rows.length) break; continue; }
    const cells = line.slice(1, line.trimEnd().endsWith("|") ? line.trimEnd().length - 1 : undefined)
      .split(/(?<!\\)\|/).map(cell => cell.trim().replace(/\\\|/g, "|"));
    rows.push(cells);
  }
  return rows.slice(2);
}

function codeBlocks(body, language) {
  return [...body.matchAll(/^```(\w*)\n([\s\S]*?)^```$/gm)].filter(match => match[1] === language).map(match => match[2]);
}

/** Exports of every module in web/ui, by file name. */
function moduleExports() {
  const modules = new Map();
  for (const file of fs.readdirSync(uiDir).filter(name => name.endsWith(".js")).sort()) {
    modules.set(file, readModule(fs.readFileSync(path.join(uiDir, file), "utf8")));
  }
  const names = file => {
    const module = modules.get(file);
    if (!module) return [];
    return [...module.declared.map(item => item.name), ...module.reexports.flatMap(item => item.names?.map(name => name.outer) ?? [])];
  };
  return { modules, names };
}

/** The file a package import specifier maps to, through the package's `exports`. */
function entryFile(specifier) {
  const exportsMap = JSON.parse(read("web/ui/package.json")).exports;
  const key = specifier === PACKAGE ? "." : specifier.startsWith(`${PACKAGE}/`) ? `./${specifier.slice(PACKAGE.length + 1)}` : null;
  return key && exportsMap[key] ? exportsMap[key].replace(/^\.\//, "") : null;
}

/** JSDoc parameters of an exported function: name, whether it is required, its default. */
export function jsdocParams(source, name) {
  const at = source.search(new RegExp(`^export\\s+function\\s+${escape(name)}\\b`, "m"));
  if (at < 0) return null;
  const start = source.lastIndexOf("/**", at);
  const block = start < 0 ? "" : source.slice(start, at);
  const params = [...block.matchAll(/@param\s+\{[^}]*\}\s+(\[)?([\w$.]+)(?:=([^\]]+))?\]?/g)]
    .map(match => ({ path: match[2], optional: Boolean(match[1]), fallback: match[3] ?? null }));
  const containers = new Set(params.filter(param => params.some(other => other.path.startsWith(`${param.path}.`))).map(param => param.path));
  const types = [...block.matchAll(/@param\s+\{([^}]*)\}/g)].map(match => match[1]).join(" ");
  return { params: params.filter(param => !containers.has(param.path)).map(param => ({ ...param, name: param.path.split(".").pop() })), types };
}

/** Body of an exported function, from its declaration to the closing brace at the start of a line. */
function functionBody(source, name) {
  const at = source.search(new RegExp(`^export\\s+function\\s+${escape(name)}\\b`, "m"));
  if (at < 0) return "";
  const end = source.indexOf("\n}", at);
  return source.slice(at, end < 0 ? undefined : end);
}

/** The `gr-` classes a function body sets through `className` or `classList.add`. */
export function classesSet(body) {
  const found = new Set();
  for (const match of body.matchAll(/className\s*=\s*"([^"]*)"/g)) for (const name of match[1].split(/\s+/)) if (name.startsWith("gr-")) found.add(name);
  for (const match of body.matchAll(/classList\.add\(([^)]*)\)/g)) for (const name of match[1].matchAll(/["'](gr-[\w-]+)["']/g)) found.add(name[1]);
  return found;
}

/** Rules of a stylesheet as selector text and the `--gr-` tokens their declarations read. */
export function cssRules(css) {
  const clean = css.replace(/\/\*[\s\S]*?\*\//g, "");
  return [...clean.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(match => ({
    selector: match[1].trim(),
    tokens: [...match[2].matchAll(/var\((--gr-[\w-]+)/g)].map(token => token[1]),
  }));
}

const version = text => (text.match(/^(\d+)\.(\d+)\.(\d+)$/) ?? []).slice(1).map(Number);
const newer = (a, b) => { for (let i = 0; i < 3; i += 1) if (a[i] !== b[i]) return a[i] > b[i]; return false; };

/** Checks every page and returns a list of problems, each `file: message`. */
export function checkPages(pages = readPages()) {
  const problems = [];
  const fail = (file, message) => problems.push(`${file}: ${message}`);
  const { names } = moduleExports();
  const packageVersion = version(JSON.parse(read("web/ui/package.json")).version);
  const css = read("web/ui/components.css");
  const rules = cssRules(css);
  const dioxus = fs.readdirSync(path.join(repoRoot, "graphite-dioxus/src"), { recursive: true })
    .filter(file => file.endsWith(".rs")).map(file => read(path.join("graphite-dioxus/src", file))).join("\n");
  const covered = new Set();
  const index = pages.get("index.md") ?? "";
  if (!pages.has("index.md")) fail("index.md", "missing");

  for (const [file, text] of pages) {
    // Links, repository paths, tickets and banned words apply to every page, the index and the standard too.
    for (const [, target] of text.matchAll(/\]\(([^)\s]+)\)/g)) {
      if (/^[a-z]+:/.test(target) || target.startsWith("#")) continue;
      const [target_path] = target.split("#");
      const resolved = path.posix.normalize(path.posix.join(docsPath, target_path));
      const inPages = path.posix.dirname(resolved) === docsPath && pages.has(path.posix.basename(resolved));
      if (!inPages && !exists(resolved)) fail(file, `link ${target} does not resolve`);
    }
    for (const span of ticks(text)) {
      if (/^(web|docs|graphite-[a-z]+|\.github)\/[\w./-]+$/.test(span) && !exists(span)) fail(file, `path \`${span}\` does not exist`);
    }
    for (const match of text.matchAll(/\b[A-Z]{2,6}-\d+\b/g)) fail(file, `names a ticket: ${match[0]}`);
    if (file === "STANDARD.md") continue; // It names the words it bans.
    for (const match of text.matchAll(/\b(simply|just)\b/gi)) fail(file, `uses "${match[0]}"`);
    if (NOT_PAGES.has(file)) continue;
    if (!new RegExp(`\\]\\(${escape(file)}\\)`).test(index)) fail(file, "is not listed in index.md");

    const theming = file === "theming.md";
    const page = parsePage(text);
    if (!page.title) fail(file, "does not start with a `# ` title");
    if (!page.summary || page.summary.startsWith("#")) fail(file, "has no summary line under the title");
    const expected = theming ? THEMING_SECTIONS : COMPONENT_SECTIONS;
    const headings = page.sections.map(section => section.heading);
    if (headings.join("|") !== expected.join("|")) fail(file, `sections are [${headings.join(", ")}], expected [${expected.join(", ")}]`);
    const section = heading => page.sections.find(item => item.heading === heading)?.body ?? "";

    // Facts.
    const facts = tableRows(section("Facts"));
    const factNames = theming ? THEMING_FACTS : COMPONENT_FACTS;
    if (facts.map(row => row[0]).join("|") !== factNames.join("|")) fail(file, `Facts rows are [${facts.map(row => row[0]).join(", ")}], expected [${factNames.join(", ")}]`);
    const fact = name => facts.find(row => row[0] === name)?.[1] ?? "";
    const exportsNamed = ticks(fact("Export"));
    const sources = ticks(fact("Source"));
    if (!exportsNamed.length) fail(file, "Export row names no export");
    if (!sources.length) fail(file, "Source row names no path");
    const sourceText = new Map();
    for (const source of sources) {
      if (!exists(source)) fail(file, `Source \`${source}\` does not exist`);
      else sourceText.set(source, read(source));
    }
    for (const name of exportsNamed) {
      const home = sources.find(source => source.endsWith(".js") && names(path.posix.basename(source)).includes(name));
      if (!home) { fail(file, `Export \`${name}\` is not an export of a Source module`); continue; }
      covered.add(name);
    }
    const checked = version(fact("Checked at"));
    if (checked.length !== 3) fail(file, `Checked at "${fact("Checked at")}" is not a version`);
    else if (newer(checked, packageVersion)) fail(file, `Checked at ${fact("Checked at")} is newer than the package, ${packageVersion.join(".")}`);

    // Options: every JSDoc parameter of every export, with its default.
    const options = tableRows(section("Options"));
    for (const name of exportsNamed) {
      const source = sources.find(item => names(path.posix.basename(item)).includes(name));
      const doc = source && jsdocParams(sourceText.get(source) ?? "", name);
      if (!doc) continue;
      for (const param of doc.params) {
        const row = options.find(cells => ticks(cells[0] ?? "").includes(param.name));
        if (!row) { fail(file, `Options has no row for \`${param.name}\` of \`${name}\``); continue; }
        if (!param.optional && !/required/.test(row[1] ?? "")) fail(file, `Options row \`${param.name}\` should say required`);
        if (param.fallback && !(row[1] ?? "").includes(param.fallback)) fail(file, `Options row \`${param.name}\` default should be ${param.fallback}`);
      }
      // Typedefs a parameter takes: the typedef and each property are named on the page.
      for (const [, typedef, block] of (sourceText.get(source) ?? "").matchAll(/@typedef\s+\{[^}]*\}\s+(\w+)([\s\S]*?)\*\//g)) {
        if (!new RegExp(`\\b${typedef}\\b`).test(doc.types)) continue;
        for (const property of [typedef, ...[...block.matchAll(/@property\s+\{[^}]*\}\s+\[?(\w+)/g)].map(match => match[1])]) {
          if (!ticks(text).includes(property)) fail(file, `\`${property}\` of \`${typedef}\` is not named on the page`);
        }
      }
    }

    // Verified by and Limits.
    const verified = [];
    for (const line of section("Verified by").split("\n").filter(item => item.trim())) {
      const match = /^- `([^`]+)`: `([^`]+)`$/.exec(line.trim());
      if (!match) { fail(file, `Verified by line is not "- \`file\`: \`check\`": ${line.trim()}`); continue; }
      const [, testFile, label] = match;
      verified.push(label);
      if (!exists(testFile)) { fail(file, `Verified by file \`${testFile}\` does not exist`); continue; }
      const source = read(testFile);
      const found = testFile.endsWith(".rs") ? new RegExp(`\\bfn ${escape(label)}\\(`).test(source) : new RegExp(`["'\`]${escape(label)}`).test(source);
      if (!found) fail(file, `Verified by check \`${label}\` is not in \`${testFile}\``);
    }
    if (!verified.length) fail(file, "Verified by lists no check");
    const limits = tableRows(section("Limits and edge cases"));
    if (!limits.length) fail(file, "Limits and edge cases has no rows");
    for (const row of limits) {
      const test = row[2] ?? "";
      if (test === "no test yet") continue;
      const named = ticks(test);
      if (!named.length) fail(file, `Limits row "${row[0]}" names no check and does not say no test yet`);
      for (const label of named) if (!verified.includes(label)) fail(file, `Limits row "${row[0]}" names \`${label}\`, which Verified by does not list`);
    }

    // Quick start: imports only package exports.
    const snippets = codeBlocks(section("Quick start"), "js");
    if (!snippets.length) fail(file, "Quick start has no js snippet");
    for (const snippet of snippets) {
      for (const match of snippet.matchAll(/^import\s+([\s\S]*?)\s+from\s+["']([^"']+)["']/gm)) {
        const entry = entryFile(match[2]);
        if (!entry) { fail(file, `Quick start imports ${match[2]}, which is not a package entry`); continue; }
        const imported = /^\{([^}]*)\}$/.exec(match[1].trim());
        if (!imported) { fail(file, `Quick start import from ${match[2]} is not a named import`); continue; }
        for (const name of imported[1].split(",").map(item => item.trim().split(/\s+as\s+/)[0]).filter(Boolean)) {
          if (!names(entry).includes(name)) fail(file, `Quick start imports \`${name}\`, which ${match[2]} does not export`);
        }
      }
    }

    if (theming) { checkTheming(file, text, section, fail); continue; }

    // Classes and tokens.
    const classes = ticks(fact("Classes")).map(item => item.replace(/^\./, ""));
    const set = new Set();
    for (const name of exportsNamed) {
      const source = sources.find(item => names(path.posix.basename(item)).includes(name));
      for (const item of classesSet(functionBody(sourceText.get(source) ?? "", name))) set.add(item);
    }
    for (const item of set) if (!classes.includes(item)) fail(file, `Classes row does not name \`.${item}\`, which the source sets`);
    const appearance = ticks(section("Appearance and states"));
    for (const item of classes) {
      if (!set.has(item)) fail(file, `Classes row names \`.${item}\`, which the source does not set`);
      const pattern = new RegExp(`\\.${escape(item)}(?![\\w-])`);
      for (const rule of rules.filter(candidate => pattern.test(candidate.selector))) {
        for (const token of rule.tokens) {
          if (!appearance.includes(token)) fail(file, `Appearance and states does not name \`${token}\`, read by \`${rule.selector}\``);
        }
      }
    }
    const component = ticks(fact("Dioxus"))[0];
    if (fact("Dioxus") !== "none" && (!component || !new RegExp(`pub fn ${escape(component)}\\(`).test(dioxus))) fail(file, `Dioxus component ${fact("Dioxus")} is not in graphite-dioxus`);
  }

  for (const file of fs.readdirSync(uiDir).filter(name => name.endsWith(".js"))) {
    const module = readModule(fs.readFileSync(path.join(uiDir, file), "utf8"));
    for (const item of module.declared) {
      if (!covered.has(item.name)) fail("index.md", `export \`${item.name}\` of web/ui/${file} has no reference page`);
    }
  }
  return problems;
}

function checkTheming(file, text, section, fail) {
  const named = new Set(ticks(text));
  const catalog = read("web/ui/theme-catalog.js");
  const themes = [...catalog.matchAll(/\["([\w-]+)",\s*"([^"]+)"\]/g)].map(match => [match[1], match[2]]);
  const rows = tableRows(section("Themes"));
  for (const [id, name] of themes) {
    const row = rows.find(cells => ticks(cells[0] ?? "").includes(id));
    if (!row) { fail(file, `Themes has no row for \`${id}\``); continue; }
    if (row[1] !== name) fail(file, `Themes row \`${id}\` name is "${row[1]}", the catalog says "${name}"`);
    for (const swatch of [`--gr-swatch-${id}-a`, `--gr-swatch-${id}-b`]) if (!ticks(row[2] ?? "").includes(swatch)) fail(file, `Themes row \`${id}\` does not name \`${swatch}\``);
  }
  const tokens = new Set(ticks(section("Tokens")));
  const defined = new Set([...read("web/ui/tokens.css").matchAll(/^\s*(--gr-[\w-]+)\s*:/gm), ...read("web/ui/components.css").matchAll(/(--gr-[\w-]+)\s*:/g)].map(match => match[1]));
  for (const token of defined) {
    if (token.startsWith("--gr-swatch-")) { if (!named.has(token)) fail(file, `\`${token}\` is not named on the page`); }
    else if (!tokens.has(token)) fail(file, `Tokens does not name \`${token}\``);
  }
  const options = tableRows(section("Options"));
  for (const [, key, fallback] of read("web/ui/theme-bootstrap.js").matchAll(/dataset\.(\w+)\s*\|\|\s*"([^"]*)"/g)) {
    const attribute = `data-${key.replace(/[A-Z]/g, letter => `-${letter.toLowerCase()}`)}`;
    const row = options.find(cells => ticks(cells[0] ?? "").includes(attribute));
    if (!row) fail(file, `Options has no row for the head script attribute \`${attribute}\``);
    else if (!(row[1] ?? "").includes(`"${fallback}"`)) fail(file, `Options row \`${attribute}\` default should be "${fallback}"`);
  }
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const problems = checkPages();
  for (const problem of problems) console.error(problem);
  console.log(`${readPages().size} pages, ${problems.length} problem(s)`);
  process.exitCode = problems.length ? 1 : 0;
}
