# Web component documentation standard

Every component of the web UI package (`@moonbase2090/graphite-ui`) has one page in this folder, and the theming reference covers the theme catalog, the tokens and how a theme is chosen. This standard says what a page holds, in what order, and how its claims stay true. It follows the element documentation standard of the Lunatui widgets, adapted to ES modules, CSS and the accessibility tree. Start from [`templates/component.md`](templates/component.md).

The JSDoc on each export stays the reference for each parameter. The page is for the person choosing and wiring the component: when to use it, what markup it builds, which tokens paint it, how a person and an agent drive it, and what it does at the edges.

## Rules

1. **One page per component.** The file is the component's name in kebab case: `button.md`, `confirm-dialog.md`. Helpers that only serve one component, such as a typedef, are documented on its page.
2. **Fixed sections, in this order, with these exact headings.** The check enforces them (see Check).
3. **Every claim is backed.** A statement about behavior is true of the code at the "Checked at" version and tied to a check a reader can find. A row in Limits and edge cases names its check; a row with no check says `no test yet`, a gap to close, not a hidden one.
4. **Complete.** Every parameter and option in the JSDoc of the page's exports is a row of the Options table, with the JSDoc default where there is one. Every `--gr-` token the component's CSS classes read is named under Appearance and states. Every export of the package is named on a page.
5. **Plain terms.** Say what the component does in the order a person meets it. Use the names in the code. No marketing words, and no "simply" or "just".
6. **Examples run.** The Quick start snippet imports only from the package and only names the package exports. The browser check runs every Quick start snippet in a page and fails on an error.
7. **Agents are first-class.** The Named control and agent section says which role and accessible name an agent finds the component by, what it does with it, and what happens then. The browser check drives every component that way, by role and name only.

## Sections

| Heading | What goes in it |
|---|---|
| `# <Name>` and one summary line | One sentence a person can match against what they need. |
| `## Facts` | The Facts table below. |
| `## When to use` | What the component is for, and what to use instead for nearby needs. |
| `## Quick start` | One `js` snippet: the shortest code that builds the component and handles its input. |
| `## Options` | A table of `Option`, `Default`, `Effect`, one row per parameter or option. A required one says `required`. |
| `## Appearance and states` | The markup it builds, each variant and state and how it looks, and the tokens that paint it. Say which states the component sets and which the app sets. |
| `## Layout` | How it sizes, and what it does when narrow, empty or long. |
| `## Input and events` | Which events it listens to, what it calls, who owns the state, and what the app does in return. |
| `## Named control and agent` | The role and accessible name, how an agent finds and drives it, and what it refuses. |
| `## Limits and edge cases` | A table of `Case`, `What happens`, `Test`. |
| `## Related` | Links to neighbouring pages and design docs. |
| `## Verified by` | A list of checks, one per line: the test file in backticks, a colon, and the check's name in backticks. |

## Facts table

The first table on the page, under `## Facts`, with these rows in this order. A row that does not apply says `none`.

| Row | Content |
|---|---|
| Export | The exported functions, in backticks. |
| Import | The package entry to import from, in backticks. |
| Source | Repository paths of the modules, in backticks. Each Export is an export of one of them. |
| Markup | The root element it builds. |
| Classes | The CSS classes it sets, in backticks. The token check reads the rules of `web/ui/components.css` that use them. |
| Role | The ARIA role an agent finds it by. |
| Agent actions | What an agent does with it: click, fill, select, check, press a key. |
| State | Who owns the component's state, or `none`. |
| Dioxus | The matching component of `graphite-dioxus`, or `none`. |
| Checked at | The package version the page was last checked against. |

The theming reference has its own sections: Facts (Export, Import, Source, Checked at), Themes, Choosing a theme, Options, Tokens, Limits and edge cases, Related and Verified by. Its Themes table has one row per catalog theme with its id, its name and its two swatch tokens, and its Tokens table names every token the token sheet and `components.css` define.

## Check

```sh
node --test web/ui/tests/*.test.mjs
cd web/ui && npm run test:browser
```

The first command runs `web/ui/tests/reference-pages.test.mjs`, which runs the page check in `web/ui/tests/check-pages.mjs` (also runnable alone with `node web/ui/tests/check-pages.mjs`). It reads every page in this folder and checks:

- the section headings and their order, and the Facts rows and their order;
- that each Source path exists and each Export is an export of a Source module;
- that every exported function of the package is on some page's Export row, so a new component cannot land without a page;
- that every JSDoc parameter and option of each export has an Options row, with the JSDoc default in its Default cell;
- that every token read by the rules for each listed class is named under Appearance and states, and that each class is set by the source and styled in `components.css`;
- that the Dioxus component exists in `graphite-dioxus`;
- that every Verified by check exists in its file, and every Limits row names one of them or says `no test yet`;
- that the Quick start imports only names the package exports;
- that every relative link resolves, every repository path in backticks exists, and the page names no ticket;
- that the index lists every page;
- for the theming reference, that every catalog theme, every swatch token, every defined token and every attribute the head script reads is on the page.

The same test file breaks a copy of the real pages in each of these ways, one at a time, and fails unless the check rejects each one.

The second command is the browser check, `web/ui/tests/contracts.cjs`. It runs every Quick start snippet and fails when one throws or adds nothing to the page, and it drives each component by role and accessible name; those checks are named `agent: <component>`. The `Web UI` workflow runs both commands on every change under `web/`.

The check does not read prose. A reviewer reads the page against the code.

## Reviewing a page

- Each default in Options matches the code, not only the JSDoc.
- Each state under Appearance and states is drawn that way: open the gallery, or find the check that shows it.
- The Named control section matches what the `agent:` check does.
- No behavior is claimed that no check or code shows. A claim with no check goes in Limits as `no test yet`.
- The page names no ticket, seat, tool or person.

## Adding a component

1. Copy `templates/component.md` to `<name>.md` and fill every section.
2. Add it to [`index.md`](index.md).
3. Add an `agent: <name>` step to the browser check that finds it by role and name and drives it.
4. Run both commands above and fix what they name.
5. When the component's behavior changes later, the same change updates its page and its "Checked at".
