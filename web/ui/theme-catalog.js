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
 * Every theme id the menu and `initializeTheme` accept: `graphite` first, then the ids in {@link themes}.
 *
 * @type {ReadonlyArray<string>}
 */
export const themeIds = Object.freeze(["graphite", ...themes.map(([id]) => id)]);
