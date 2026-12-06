# Confirm dialog

A modal native `<dialog>` that asks one question and runs a callback only when the person confirms.

## Facts

| Fact | Value |
|---|---|
| Export | `confirmDialog` |
| Import | `@moonbase2090/graphite-ui` |
| Source | `web/ui/dialog.js` |
| Markup | `<dialog class="gr-dialog" aria-labelledby>` holding the message and a row of two buttons |
| Classes | `.gr-dialog`, `.gr-dialog-actions` |
| Role | dialog |
| Agent actions | click, press Escape |
| State | the dialog: it opens itself, and removes itself when it closes |
| Dioxus | `ConfirmDialog` |
| Checked at | 0.1.8 |

## When to use

Use it before an action that is hard to undo, such as deleting a room. It asks a yes-or-no question; it does not hold a form. For an action that needs no confirmation, use a [button](button.md) alone.

## Quick start

```js
import { button, confirmDialog } from "@moonbase2090/graphite-ui";

const room = document.createElement("p");
room.textContent = "General";
const remove = button("Delete room", () => {
  confirmDialog("Delete this room?", () => room.remove(), { confirmLabel: "Delete" });
}, "danger");
document.body.append(room, remove);
```

## Options

| Option | Default | Effect |
|---|---|---|
| `message` | required | The question, set as text content. It is also the dialog's accessible name. |
| `onConfirm` | required | Called with no arguments after the dialog closes on the confirm button. |
| `confirmLabel` | `"OK"` | Label of the confirm button. |
| `cancelLabel` | `"Cancel"` | Label of the cancel button. |

## Appearance and states

`confirmDialog` builds the dialog, appends it to `document.body`, opens it with `showModal()` and returns it. Inside are the message paragraph, with the id `gr-confirm-<n>` that `aria-labelledby` points at, and `div.gr-dialog-actions` with a ghost cancel [button](button.md) then a primary confirm button.

| Part | How it looks | Tokens |
|---|---|---|
| Dialog | Ink on the surface, a 1px control edge, rounded corners, a sheet shadow, `--gr-space-3` padding. | `--gr-ink`, `--gr-surface`, `--gr-control-edge`, `--gr-radius`, `--gr-shadow-sheet`, `--gr-space-3` |
| Backdrop | The page behind is dimmed. | `--gr-backdrop` |
| Buttons | A row at the end of the dialog with a small gap; each button looks as on the [button page](button.md). | `--gr-space-2` |

The dialog has one state, open. It removes itself from the document as it closes.

## Layout

The dialog is at most 32rem wide, and at most the viewport width less 2rem, so it keeps a margin on a phone. The browser centers it. A long message wraps. The buttons sit at the inline end; cancel comes first.

## Input and events

Focus starts on cancel. The cancel button closes the dialog with the return value `cancel`, the confirm button with `confirm`, and Escape closes it through the browser with an empty return value. On `close` the dialog removes itself, then calls `onConfirm` when the return value is `confirm`. Cancel and Escape call nothing. The app keeps nothing: each call builds a new dialog.

## Named control and agent

An agent finds it by role `dialog` and its accessible name, the `message`. It answers by clicking the button named `confirmLabel` or `cancelLabel` inside it, or by pressing Escape. The dialog is modal, so the page behind it is inert until it closes. After any answer the dialog is gone from the accessibility tree, and only the confirm answer runs `onConfirm`.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Escape | The dialog closes and is removed; `onConfirm` is not called. | `agent: confirm dialog` |
| Cancel | The dialog closes and is removed; `onConfirm` is not called. | `agent: confirm dialog` |
| Confirm | The dialog is removed, then `onConfirm` runs once. | `dialog did not confirm and close` |
| Focus when it opens | Cancel has focus. | `agent: confirm dialog` |
| The accessible name | `aria-labelledby` points at the message. | `component behavior mismatch` |
| The app calls `close()` on the returned dialog | It is removed and `onConfirm` is not called, unless the app passes `"confirm"` as the return value. | no test yet |
| Two dialogs open at once | Each gets its own message id; the newer is on top. | no test yet |

## Related

- [Button](button.md)
- [Web UI design](../../../docs/web-ui-design.md)
- [Index](index.md)

## Verified by

- `web/ui/tests/contracts.cjs`: `agent: confirm dialog`
- `web/ui/tests/contracts.cjs`: `dialog did not confirm and close`
- `web/ui/tests/contracts.cjs`: `component behavior mismatch`
