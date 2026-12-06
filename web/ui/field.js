/**
 * Build a labeled field and preserve the shared accessible-name contract.
 *
 * Returns a `div.gr-field` holding a `<label for>` and the control, followed by
 * optional help and error paragraphs. The control gets the given `id` and the
 * class `gr-select` (for a `<select>`) or `gr-input`. Visible help and error
 * text is listed in the control's `aria-describedby`, and an error also sets
 * `aria-invalid="true"`.
 *
 * @param {object} options Field options.
 * @param {string} options.id Id given to the control; the label points at it and the help and error ids derive from it.
 * @param {string} options.label Visible label text.
 * @param {HTMLElement} options.control The native control to wrap (`input`, `select` or `textarea`).
 * @param {string} [options.help] Help text shown under the control, with the id `<id>-help`.
 * @param {string} [options.error] Error text shown under the control, with the id `<id>-error`.
 * @returns {HTMLDivElement} The new field wrapper.
 * @throws {TypeError} When `id`, `label` or `control` is missing.
 * @example
 * const name = document.createElement("input");
 * form.append(field({ id: "name", label: "Name", control: name, help: "As on your badge." }));
 */
export function field({ id, label, control, help, error }) {
  if (!id || !control || !label) throw new TypeError("id, label, and control are required");
  const root = document.createElement("div");
  root.className = "gr-field";
  const labelElement = document.createElement("label");
  labelElement.htmlFor = id;
  labelElement.textContent = label;
  control.id = id;
  control.classList.add(control instanceof HTMLSelectElement ? "gr-select" : "gr-input");
  root.append(labelElement, control);
  const describedBy = [];
  if (help) {
    const helpElement = document.createElement("p");
    helpElement.id = `${id}-help`;
    helpElement.className = "gr-field-help";
    helpElement.textContent = help;
    root.append(helpElement);
    describedBy.push(helpElement.id);
  }
  if (error) {
    const errorElement = document.createElement("p");
    errorElement.id = `${id}-error`;
    errorElement.className = "gr-field-error";
    errorElement.textContent = error;
    root.append(errorElement);
    control.setAttribute("aria-invalid", "true");
    describedBy.push(errorElement.id);
  } else {
    control.removeAttribute("aria-invalid");
  }
  if (describedBy.length) control.setAttribute("aria-describedby", describedBy.join(" "));
  else control.removeAttribute("aria-describedby");
  return root;
}
