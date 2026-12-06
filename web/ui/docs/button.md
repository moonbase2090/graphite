# Button

A native `<button>` in one of three weights, with an optional click handler.

## Facts

| Fact | Value |
|---|---|
| Export | `button` |
| Import | `@moonbase2090/graphite-ui` |
| Source | `web/ui/button.js` |
| Markup | `<button type="button" class="gr-button" data-variant="primary">` |
| Classes | `.gr-button` |
| Role | button |
| Agent actions | click |
| State | none |
| Dioxus | `Button` |
| Checked at | 0.1.8 |

## When to use

Use it for an action on the current screen: save, delete, open a dialog. Use a link for a move to another page; the [side rail](side-rail.md) and the [room list](room-list.md) build those. To ask before a destructive action, open a [confirm dialog](confirm-dialog.md) from the button.

## Quick start

```js
import { button } from "@moonbase2090/graphite-ui";

const save = button("Save", event => { event.currentTarget.textContent = "Saved"; });
document.body.append(save);
```

## Options

| Option | Default | Effect |
|---|---|---|
| `text` | required | The label, set as text content. It is never parsed as HTML. |
| `action` | none | Called with the click event. Without it the button has no handler; the app can add one. |
| `variant` | `"primary"` | `"primary"`, `"ghost"` or `"danger"`, written to `data-variant`. Any other value throws a `TypeError`. |

## Appearance and states

The button is `<button type="button" class="gr-button" data-variant="...">`, so it never submits a form it sits in.

| Variant or state | How it looks | Tokens |
|---|---|---|
| Every variant | Text in ink on the surface, a 1px control edge, rounded corners. | `--gr-ink`, `--gr-surface`, `--gr-control-edge`, `--gr-radius` |
| Size | At least the target height, with `--gr-space-2` padding above and below and `--gr-space-3` at the sides. | `--gr-target`, `--gr-space-2`, `--gr-space-3` |
| `primary` | Filled with the accent, text in the on-accent color. | `--gr-accent`, `--gr-on-accent`, `--gr-control-edge` |
| `ghost` | No fill: the background is transparent. | none |
| `danger` | The text takes the fault color; the fill stays the surface. | `--gr-fault` |
| Keyboard focus | A 2px accent outline, 2px outside the edge. | `--gr-accent` |
| Forced colors | The border becomes `ButtonText` and the focus outline `Highlight`. | none |

The app sets every state the browser does not: there is no disabled style of its own, so a `disabled` button keeps the browser's look.

## Layout

The height is at least `--gr-target`: 24px, or 44px where the main pointer is coarse. Padding is `--gr-space-2` above and below and `--gr-space-3` at the sides. The width follows the label.

## Input and events

The button listens to `click` only when `action` is given, and calls it with the `MouseEvent`. A keyboard press of Enter or Space fires the same `click`, as for any native button. The button keeps no state; the app owns what the action changes.

## Named control and agent

An agent finds it by role `button` and its accessible name, which is the `text`. An [icon](icon.md) put inside it is hidden from the accessibility tree, so the name stays the text. The agent clicks it; that runs `action`. A button with no `action` does nothing when clicked.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| A variant other than the three | `button` throws `TypeError: Unknown button variant: <variant>`. | `component edge mismatch` |
| An icon inside the button | The accessible name stays the text, and no image is exposed. | `agent: button` |
| A click | `action` runs once with the event. | `agent: button` |
| No `action` | The button is built with no handler. | no test yet |
| A `disabled` button | No style of its own; the browser's disabled look applies. | no test yet |

## Related

- [Confirm dialog](confirm-dialog.md), which builds its two buttons with `button`.
- [Icon](icon.md)
- [Web UI design](../../../docs/web-ui-design.md)
- [Index](index.md)

## Verified by

- `web/ui/tests/contracts.cjs`: `agent: button`
- `web/ui/tests/contracts.cjs`: `component edge mismatch`
