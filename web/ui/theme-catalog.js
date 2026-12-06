/**
 * Theme ids and display names preserved by the Graphite token export, in menu order.
 *
 * @type {ReadonlyArray<readonly [id: string, name: string]>}
 */
export const themes = Object.freeze([
  ["graphite", "Graphite"], ["indigo", "Indigo"], ["mono-slate", "Slate"], ["forest-mint", "Forest Mint"],
  ["mono-sand", "Sand"], ["analog-azure", "Azure Tide"],
  ["midnight-indigo", "Midnight Indigo"], ["comp-coral", "Mint Coral"],
]);

/**
 * Every theme id the menu and `initializeTheme` accept: the ids in {@link themes}, in the same order, once each.
 *
 * @type {ReadonlyArray<string>}
 */
export const themeIds = Object.freeze(themes.map(([id]) => id));
