# Element documentation standard

Every Graphite chrome element has one page in this folder. An element is a piece of window chrome a host draws and hit-tests: the tabs bar, the side rail, the sidebar, the pane chrome, the legend, the theme picker, and the small lunatui widgets. Each element is a renderer-independent layout in `graphite-core` and, for most of them, a widget in `graphite-tui` (Ratatui) and in `graphite-lunatui` that draw the same layout cell for cell. This standard says what a page contains, in what order, and how a claim on it is kept honest. It follows the element documentation standard of the Lunatui widgets. Start from [`templates/element.md`](templates/element.md).

The rustdoc on each item stays the reference for that item. The element page is for the person choosing and wiring the element: when to use it, what it needs, how it looks in each state, how a host and an agent drive it. It indexes the items and adds what rustdoc cannot show across crates.

## Rules

1. **One page per element family.** The file is the widget's name in kebab case: `tabs-bar.md`, `pane-chrome.md`. The core layout, its hit testing and its widgets in both crates share one page. A helper that only serves one element, such as a status enum, is documented on that element's page.
2. **Fixed sections, in this order, with these exact headings.** A test enforces them (see Check).
3. **Every claim is backed.** A statement about behavior is true of the code at the "Checked at" version and is tied to a test or to a line a reader can find. A row in Limits and edge cases names its test; a row with no test says `no test yet`, which is a gap to close, not a hidden one.
4. **Complete.** Every public function, type, constant, field and enum variant in the Source files of the Facts table appears in backticks on the page. Every token the element's widgets paint with appears under Appearance and states. When a source file holds several elements, the Source row follows the path with the item names in backticks, such as `` `graphite-tui/src/layout.rs` (`tabs_bar_layout`) ``, and the check reads only those items and their impl blocks.
5. **Plain terms.** Say what the element does in the order a person meets it. Use the names in the code. Say "cell", "row", "pixel" as the rest of the docs do. No marketing words, and no "simply" or "just".
6. **Examples compile and run.** The Quick start is one `rust` snippet. It is compiled and run as a doctest of `graphite-tui`, or of `graphite-lunatui` for an element only that crate has, through an `include_str!` of the page in that crate's `lib.rs`.
7. **Agents are first-class.** The Named control and agent section covers the five things an agent does with chrome: focus, select, switch tab, expand and read state. Each says how an agent or host does it today, or names the gap.

## Sections

| Heading | What goes in it |
|---|---|
| `# <Name>` and one summary line | One sentence a person can match against what they need. |
| `## Facts` | The Facts table below. |
| `## When to use` | What the element is for, and what to use instead for nearby needs, with links to their pages. |
| `## Quick start` | The shortest snippet that lays the element out, draws it and resolves a point on it. |
| `## Construction` | A table of `Item`, `Default`, `Effect`: the layout function's inputs, the widget's `new` arguments, and the input fields. A required input says `required`. |
| `## Appearance and states` | What each part and state looks like, with the tokens used. Say which states the widget paints itself and which the host sets. |
| `## Layout` | How it measures and scales, and what it does when the area is too small, empty or wide. |
| `## Input and state` | What the hit test returns for a point, who owns the state, and what the host does each frame. |
| `## Named control and agent` | The Agent table below, then the role and the actions it registers, if any. |
| `## Limits and edge cases` | A table of `Case`, `What happens`, `Test`. |
| `## Related` | Links to neighbouring pages and design docs. |
| `## Verified by` | A list of `` `path::test_name` ``, one per line. These are the tests that make the page's claims true. |

## Facts table

The first table on the page, under `## Facts`, with these rows in this order. A row that does not apply says `none`.

| Row | Content |
|---|---|
| Type | The public types with their crate path. |
| Crate | The crates that own them. |
| Feature | The Cargo feature that enables it, or `always on`. |
| Source | Repository paths of the source files, in backticks. The completeness check reads these. |
| Role | The accessibility role it reports, or `none`. |
| Agent actions | The actions it registers for an agent, or `none`. |
| State | What the host keeps for it between frames, or `none`. |
| Checked at | The workspace version the page was last checked against. |

## Agent table

The Named control and agent section starts with a table of `Action`, `How`, `Gap`, with one row for each of focus, select, switch tab, expand and read state, in that order. `How` says what an agent or host does today, through the layout, the hit test or the host's own state. `Gap` says `none`, or what is missing for an agent to do it through the element itself.

## Check

```sh
cargo test --test element_pages
cargo test -p graphite-tui --doc
cargo test --manifest-path graphite-lunatui/Cargo.toml --doc
```

The first command runs `tests/element_pages.rs`. It checks every page in this folder: the section headings and their order, the Facts rows, that each Source path exists, that every public item of each Source appears in backticks, that every token the widget sources paint with is under Appearance and states, the Agent table, that every `Verified by` test and every test named in a Limits row exists as a `fn` in its file, that every repository path written in backticks exists, every relative link resolves, the page names no ticket, the Quick start is compiled by a crate, and the index lists the page. It also fails when a widget that `graphite-tui` or `graphite-lunatui` exports is not named in the Type row of any page, so a new widget cannot land without one. `CellMetrics` is exempt. The same file breaks a copy of the real pages in each of these ways and fails unless the check rejects each one.

The other two commands compile and run every Quick start. CI runs all three: the first two in the workspace job, the third in the `graphite-lunatui` job.

The check does not read prose and does not run the tests it names. The author runs them, and the reviewer reruns them at the head.

## Reviewing a page

A reviewer reads the page against the code and checks:

- Each default in Construction matches the code.
- Each state under Appearance and states is drawn that way. Render it, or find the snapshot test that does.
- The Agent table matches what the layout and hit test return.
- No behavior is claimed that no test or code shows. A claim without a test goes in Limits as `no test yet`.
- The page does not name a ticket, a seat, a tool or a person.

## Adding an element

1. Copy `templates/element.md` to `<name>.md` and fill every section.
2. Add the element to the index in [`README.md`](README.md).
3. Add the page to the `element_pages` module in the `lib.rs` of the crate whose Quick start it uses.
4. Run the three commands above. Fix what they name.
5. When the element's behavior changes in a later change, that change updates its page and "Checked at" too.
