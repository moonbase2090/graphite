import { themeIds } from "./theme-catalog.js";

/**
 * Apply a saved theme before paint; load this module from the document head.
 *
 * Reads the saved choice for `storageKey` (a theme id string, or JSON with
 * `theme` and `scheme`), then sets `data-theme` on the root element and
 * `data-scheme` when the choice is `light` or `dark`; any other choice clears
 * `data-scheme`, so the system color scheme applies. An unknown or missing
 * theme falls back to `fallbackTheme`, then to `graphite`. A storage error is
 * treated as no saved choice.
 *
 * @param {string} storageKey Key the theme menu saves the choice under.
 * @param {string} [fallbackTheme] Theme id used when nothing valid is saved.
 * @param {Pick<Storage, "getItem">} [storage] Storage to read; `localStorage` when omitted.
 * @returns {void}
 * @example
 * initializeTheme("app.theme", "indigo");
 */
export function initializeTheme(storageKey, fallbackTheme, storage) {
  const root = document.documentElement;
  let saved = null;
  try { saved = (storage ?? globalThis.localStorage)?.getItem(storageKey); } catch { /* Use the shell defaults. */ }
  let choice;
  try { choice = saved ? JSON.parse(saved) : null; } catch { choice = saved; }
  const requestedTheme = typeof choice === "string" ? choice : choice?.theme;
  const defaultTheme = themeIds.includes(fallbackTheme) ? fallbackTheme : "graphite";
  root.dataset.theme = themeIds.includes(requestedTheme) ? requestedTheme : defaultTheme;
  if (choice?.scheme === "light" || choice?.scheme === "dark") root.dataset.scheme = choice.scheme;
  else delete root.dataset.scheme;
}
