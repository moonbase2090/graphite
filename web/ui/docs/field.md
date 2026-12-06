# Field

A label, a native control, and optional help and error text, tied together for assistive technology.

## Facts

| Fact | Value |
|---|---|
| Export | `field` |
| Import | `@moonbase2090/graphite-ui` |
| Source | `web/ui/field.js` |
| Markup | `<div class="gr-field">` holding a `<label for>`, the control, and help and error paragraphs |
| Classes | `.gr-field`, `.gr-input`, `.gr-select`, `.gr-field-help`, `.gr-field-error` |
| Role | the control's own: textbox for an input or textarea, combobox for a select |
| Agent actions | fill, select |
| State | the app: the control's value, and whether to show an error |
| Dioxus | `Field` |
| Checked at | 0.1.8 |

## When to use

Use it for every labelled form control: a text input, a textarea or a select. The app builds the control and passes it in, so any native input type works. For a choice of a theme or a color scheme, use the [theme menu](theme-menu.md).

## Quick start

```js
import { field } from "@moonbase2090/graphite-ui";

const email = document.createElement("input");
email.type = "email";
document.body.append(field({ id: "email", label: "Email", control: email, help: "Enter a work address." }));
```

## Options

| Option | Default | Effect |
|---|---|---|
| `id` | required | Set as the control's `id`, replacing any it had. The label's `for` points at it, and the help and error ids are `<id>-help` and `<id>-error`. |
| `label` | required | The label text. The label holds only this text, so it is the whole accessible name. |
| `control` | required | The native `input`, `select` or `textarea` to wrap. A `select` gets the class `gr-select`; anything else gets `gr-input`. |
| `help` | none | Help text in a `p.gr-field-help` after the control. |
| `error` | none | Error text in a `p.gr-field-error` after the help. It also sets `aria-invalid="true"` on the control. |

## Appearance and states

`field` returns `div.gr-field` with the label, the control, then the help and the error paragraphs when given. `aria-describedby` on the control lists the help id, then the error id, and is removed when there is neither.

| Part or state | How it looks | Tokens |
|---|---|---|
| Field | A grid: label, control, help and error stacked with a small gap. | `--gr-space-1` |
| Control | Ink on the surface, a 1px control edge, rounded corners, at least the target height. | `--gr-ink`, `--gr-surface`, `--gr-control-edge`, `--gr-radius`, `--gr-target`, `--gr-space-2` |
| Help text | Muted ink. | `--gr-ink-muted` |
| Error text | The fault color. | `--gr-fault` |
| Invalid input | An input with `aria-invalid="true"` gets a fault-colored edge. A select keeps its edge. | `--gr-fault` |
| Keyboard focus | A 2px accent outline on the control. | `--gr-accent` |
| Forced colors | The control's border becomes `ButtonText` and the focus outline `Highlight`. | none |

The field sets the invalid state when it is built with `error`. To clear or change an error, the app builds the field again and replaces the old one.

## Layout

The field is a one-column grid, so the label, control and text take the width of its container. The control is at least `--gr-target` high (24px, or 44px on a coarse pointer) with `--gr-space-2` padding. Long help or error text wraps.

## Input and events

The field adds no listener. The control keeps its native input: typing, picking, and the browser's own validation. The app owns the value and decides when a value is wrong, then rebuilds the field with or without `error`.

## Named control and agent

An agent finds the control by its role, textbox or combobox, and its accessible name, which is the `label`. Its description is the help text, then the error text, in that order. The agent fills a textbox or selects an option in a combobox; the field changes nothing on its own in return. An invalid control is reported as invalid.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| A missing `id`, `label` or `control` | `field` throws `TypeError: id, label, and control are required`. | `component edge mismatch` |
| A control that already had `aria-describedby` or `aria-invalid`, built with no help or error | Both attributes are removed. | `component edge mismatch` |
| A `select` control | It gets `gr-select`, not `gr-input`. | `component edge mismatch` |
| Help text only | The name is the label and the description is the help. | `default field AX mismatch` |
| Help and error | The description is the help, then the error. | `invalid field AX mismatch` |
| An agent fills and picks | The values land in the controls and the error state stays. | `agent: field` |
| The error appears after the user typed | Nothing announces it: the error has no live region. The app moves focus or announces it. | no test yet |
| An invalid `select` | No fault-colored edge: only `.gr-input` has the invalid style. | no test yet |

## Related

- [Theme menu](theme-menu.md)
- [Web UI design](../../../docs/web-ui-design.md), Field markup.
- [Index](index.md)

## Verified by

- `web/ui/tests/contracts.cjs`: `agent: field`
- `web/ui/tests/contracts.cjs`: `default field AX mismatch`
- `web/ui/tests/contracts.cjs`: `invalid field AX mismatch`
- `web/ui/tests/contracts.cjs`: `component edge mismatch`
