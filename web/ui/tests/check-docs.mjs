// Fails when an exported symbol of the web UI package has no JSDoc block.
//
//   node web/ui/tests/check-docs.mjs [package directory]
//
// The package directory defaults to web/ui. Every `*.js` file directly in it is a module of the
// package. A declared export (`export function`, `export class`, `export const`, `export let`,
// `export var`, `export default`) needs a `/** ... */` block as the last thing before it, blank
// lines aside. A name in a local `export { ... }` list needs that block on its declaration. A
// re-export (`export { ... } from`, `export * from`) needs the module it names to be a module of
// the package that exports the name, and the name is checked there. A block with nothing but
// `@typedef`, `@callback` or `@import` tags documents a type, not the export after it, so it does
// not count.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

/** `name` as a literal inside a regular expression. */
const escape = name => name.replace(/[$]/g, "\\$&");

const TYPE_ONLY_TAGS = new Set(["typedef", "callback", "import", "property", "prop", "template"]);

/** Ranges of the block comments in `source`, so text inside them is not read as code. */
function blockComments(source) {
  return [...source.matchAll(/\/\*[\s\S]*?\*\//g)].map(match => [match.index, match.index + match[0].length]);
}

/** Whether the JSDoc block `comment` says something about the code after it. */
function documents(comment) {
  if (!comment.startsWith("/**") || comment.startsWith("/***")) return false;
  const lines = comment
    .slice(3, -2)
    .split("\n")
    .map(line => line.replace(/^\s*\*?\s?/, "").trim())
    .filter(Boolean);
  const tags = lines.filter(line => line.startsWith("@")).map(line => line.slice(1).split(/\s/)[0]);
  const text = lines.filter(line => !line.startsWith("@"));
  if (text.length) return true;
  return tags.some(tag => !TYPE_ONLY_TAGS.has(tag));
}

/** Whether the code starting at `offset` has a JSDoc block right before it. */
function hasDoc(source, comments, offset) {
  const before = source.slice(0, offset).replace(/\s+$/, "");
  if (!before.endsWith("*/")) return false;
  const block = comments.find(([, end]) => end === before.length);
  return Boolean(block) && documents(source.slice(block[0], block[1]));
}

/**
 * Whether a `const`, `let` or `var` statement, read from just after its first name, declares
 * another name: a comma outside brackets and strings before the statement ends.
 */
function declaresMore(rest) {
  let depth = 0;
  let quote = null;
  for (let i = 0; i < rest.length; i += 1) {
    const char = rest[i];
    if (quote) {
      if (char === "\\") i += 1;
      else if (char === quote) quote = null;
    } else if (char === '"' || char === "'" || char === "`") quote = char;
    else if ("([{".includes(char)) depth += 1;
    else if (")]}".includes(char)) depth -= 1;
    else if (depth === 0 && char === ",") return true;
    else if (depth === 0 && (char === ";" || (char === "\n" && !/^\s*[=,.?:+\-*/|&]/.test(rest.slice(i + 1))))) return false;
  }
  return false;
}

/** The exports of one module, read from its top-level `export` statements. */
export function readModule(source) {
  const comments = blockComments(source);
  const inComment = offset => comments.some(([start, end]) => offset >= start && offset < end);
  const declared = [];
  const local = [];
  const reexports = [];
  const unsupported = [];
  for (const match of source.matchAll(/^[ \t]*export\b/gm)) {
    if (inComment(match.index)) continue;
    const start = match.index + match[0].length - "export".length;
    const rest = source.slice(start);
    const line = source.slice(start, source.indexOf("\n", start) === -1 ? undefined : source.indexOf("\n", start));
    let found;
    if ((found = /^export\s+(?:async\s+)?function\s*\*?\s*([A-Za-z_$][\w$]*)/.exec(rest))
      || (found = /^export\s+class\s+([A-Za-z_$][\w$]*)/.exec(rest))) {
      declared.push({ name: found[1], documented: hasDoc(source, comments, start) });
    } else if ((found = /^export\s+(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*(?:=|;|$)/m.exec(rest))) {
      // `export const a = 1, b = 2` exports two names under one block; ask for one per statement.
      if (declaresMore(rest.slice(found[0].length))) unsupported.push(line.trim());
      else declared.push({ name: found[1], documented: hasDoc(source, comments, start) });
    } else if (/^export\s+default\b/.test(rest)) {
      declared.push({ name: "default", documented: hasDoc(source, comments, start) });
    } else if ((found = /^export\s*\{([^}]*)\}\s*(?:from\s*(["'])([^"']+)\2)?/.exec(rest))) {
      const names = found[1]
        .split(",")
        .map(part => part.trim())
        .filter(Boolean)
        .map(part => {
          const [inner, outer = inner] = part.split(/\s+as\s+/).map(name => name.trim());
          return { inner, outer };
        });
      if (found[3]) reexports.push({ from: found[3], names });
      else local.push(...names);
    } else if ((found = /^export\s*\*\s*(?:as\s+([A-Za-z_$][\w$]*)\s*)?from\s*(["'])([^"']+)\2/.exec(rest))) {
      reexports.push({ from: found[3], star: true, as: found[1] });
    } else {
      unsupported.push(line.trim());
    }
  }
  for (const name of local) {
    const declaration = new RegExp(
      `^[ \\t]*(?:(?:async\\s+)?function\\s*\\*?\\s*${escape(name.inner)}\\b|class\\s+${escape(name.inner)}\\b|(?:const|let|var)\\s+${escape(name.inner)}\\b)`,
      "m",
    ).exec(source);
    declared.push({
      name: name.outer,
      documented: Boolean(declaration) && hasDoc(source, comments, declaration.index + declaration[0].search(/\S/)),
      missing: !declaration,
    });
  }
  return { declared, reexports, unsupported };
}

/** Checks every module of the package in `dir` and returns the report lines and the problem count. */
export function checkPackage(dir) {
  const files = fs.readdirSync(dir).filter(file => file.endsWith(".js")).sort();
  const modules = new Map(files.map(file => [`./${file}`, readModule(fs.readFileSync(path.join(dir, file), "utf8"))]));
  const lines = [];
  let problems = 0;
  let symbols = 0;
  const report = (status, file, name = "") => {
    lines.push(`${status.padEnd(12)} ${file}${name ? ` ${name}` : ""}`);
    if (status === "UNDOCUMENTED" || status === "UNSUPPORTED" || status === "UNRESOLVED") problems += 1;
  };
  for (const [file, module] of modules) {
    if (!module.declared.length && !module.reexports.length && !module.unsupported.length) {
      report("no exports", file);
      continue;
    }
    for (const statement of module.unsupported) report("UNSUPPORTED", file, statement);
    for (const { name, documented, missing } of module.declared) {
      symbols += 1;
      report(missing ? "UNRESOLVED" : documented ? "documented" : "UNDOCUMENTED", file, name);
    }
    for (const reexport of module.reexports) {
      const target = modules.get(path.posix.normalize(`./${reexport.from}`).replace(/^(?!\.)/, "./"));
      if (reexport.star) {
        symbols += 1;
        report(target ? "re-export" : "UNRESOLVED", file, `* from ${reexport.from}`);
        continue;
      }
      for (const { inner, outer } of reexport.names) {
        symbols += 1;
        const source = target?.declared.find(entry => entry.name === inner);
        if (!target || !source || source.missing) report("UNRESOLVED", file, `${outer} from ${reexport.from}`);
        else report(source.documented ? "re-export" : "UNDOCUMENTED", file, outer === inner ? outer : `${outer} (${inner})`);
      }
    }
  }
  lines.push(`${symbols} exported symbols, ${problems} ${problems === 1 ? "problem" : "problems"}`);
  return { lines, problems };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const dir = path.resolve(process.argv[2] ?? path.join(path.dirname(fileURLToPath(import.meta.url)), ".."));
  const { lines, problems } = checkPackage(dir);
  console.log(lines.join("\n"));
  process.exitCode = problems ? 1 : 0;
}
