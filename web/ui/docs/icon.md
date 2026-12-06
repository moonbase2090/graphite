# Icon

A decorative inline SVG icon, hidden from assistive technology.

## Facts

| Fact | Value |
|---|---|
| Export | `icon` |
| Import | `@moonbase2090/graphite-ui` |
| Source | `web/ui/icon.js` |
| Markup | `<svg class="gr-icon" viewBox="0 0 24 24" aria-hidden="true">` |
| Classes | `.gr-icon` |
| Role | none |
| Agent actions | none |
| State | none |
| Dioxus | `Icon` |
| Checked at | 0.1.8 |

## When to use

Use it next to a control's text, or inside an icon-only control that carries its own accessible name. Known icons are `paperclip`, `rail-collapse` and `rail-expand`. It is never the only label of a control.

## Quick start

```js
import { button, icon } from "@moonbase2090/graphite-ui";

const attach = button("Attach", undefined, "ghost");
attach.prepend(icon("paperclip"));
document.body.append(attach);
```

## Options

| Option | Default | Effect |
|---|---|---|
| `name` | required | `"paperclip"`, `"rail-collapse"` or `"rail-expand"`. Any other name throws a `TypeError`. |

## Appearance and states

The icon is a 24 by 24 `viewBox` drawn as strokes, 1.25rem square, with no fill, a 1.8 stroke width and round caps and joins. The stroke is `currentColor`, so the icon takes the text color of its parent: ink on a ghost button, the on-accent color on a primary one. It reads no token of its own: none. It has no states.

## Layout

The size is fixed at 1.25rem by 1.25rem; the icon does not grow with its container. In a flex row such as a button's content it sits inline before or after the text.

## Input and events

None. The icon listens to no event and is `focusable="false"`, so it never takes keyboard focus. Clicks go to the control that holds it.

## Named control and agent

The icon has `aria-hidden="true"`, so it is not in the accessibility tree and an agent never finds it. The agent acts on the control that holds it, by that control's role and name. An icon-only control needs its own `aria-label`; the icon adds no name.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| An unknown name | `icon` throws `TypeError: Unknown Graphite icon: <name>`. | `component edge mismatch` |
| The icon in the accessibility tree | It is hidden: `aria-hidden="true"`. | `component behavior mismatch` |
| An icon inside a button | The button's name stays its text, and no image is exposed. | `agent: button` |
| An icon-only control with no label | The control has no accessible name; the icon does not supply one. | no test yet |

## Related

- [Button](button.md)
- [Side rail](side-rail.md), for the rail toggle icons.
- [Index](index.md)

## Verified by

- `web/ui/tests/contracts.cjs`: `agent: button`
- `web/ui/tests/contracts.cjs`: `component behavior mismatch`
- `web/ui/tests/contracts.cjs`: `component edge mismatch`
