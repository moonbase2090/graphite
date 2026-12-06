/**
 * Create a native Graphite button without HTML string parsing.
 *
 * The button is a `<button type="button" class="gr-button">` whose
 * `data-variant` attribute selects the look (`primary`, `ghost` or `danger`).
 *
 * @param {string} text Visible label, set as text content.
 * @param {(event: MouseEvent) => void} [action] Click handler. Leave it out for a button with no action.
 * @param {"primary" | "ghost" | "danger"} [variant="primary"] Visual weight of the button.
 * @returns {HTMLButtonElement} The new, detached button element.
 * @throws {TypeError} When `variant` is not one of the three variants.
 * @example
 * document.body.append(button("Save", () => save(), "primary"));
 */
export function button(text, action, variant = "primary") {
  if (!["primary", "ghost", "danger"].includes(variant)) {
    throw new TypeError(`Unknown button variant: ${variant}`);
  }
  const element = document.createElement("button");
  element.type = "button";
  element.className = "gr-button";
  element.dataset.variant = variant;
  element.textContent = text;
  if (action) element.addEventListener("click", action);
  return element;
}
