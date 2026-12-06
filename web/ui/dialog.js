import { button } from "./button.js";

let dialogSequence = 0;

/**
 * Open an accessible native confirmation dialog and remove it after close.
 *
 * The dialog is a modal `<dialog class="gr-dialog">` labelled by its message,
 * with a ghost cancel button and a primary confirm button. Focus starts on
 * cancel. The element is removed from the document when it closes, and
 * `onConfirm` runs only when the user chose to confirm (not on cancel or Escape).
 *
 * @param {string} message Text of the question, set as text content.
 * @param {() => void} onConfirm Called after the dialog closes with the confirm choice.
 * @param {object} [labels] Button labels.
 * @param {string} [labels.confirmLabel="OK"] Label of the confirm button.
 * @param {string} [labels.cancelLabel="Cancel"] Label of the cancel button.
 * @returns {HTMLDialogElement} The open dialog element, already appended to `document.body`.
 * @example
 * confirmDialog("Delete this room?", () => removeRoom(), { confirmLabel: "Delete" });
 */
export function confirmDialog(message, onConfirm, { confirmLabel = "OK", cancelLabel = "Cancel" } = {}) {
  const dialog = document.createElement("dialog");
  dialog.className = "gr-dialog";
  const text = document.createElement("p");
  text.textContent = message;
  text.id = `gr-confirm-${++dialogSequence}`;
  dialog.setAttribute("aria-labelledby", text.id);
  const actions = document.createElement("div");
  actions.className = "gr-dialog-actions";
  const cancel = button(cancelLabel, () => dialog.close("cancel"), "ghost");
  const confirm = button(confirmLabel, () => dialog.close("confirm"), "primary");
  actions.append(cancel, confirm);
  dialog.append(text, actions);
  dialog.addEventListener("close", () => {
    dialog.remove();
    if (dialog.returnValue === "confirm") onConfirm();
  }, { once: true });
  document.body.append(dialog);
  dialog.showModal();
  cancel.focus();
  return dialog;
}
