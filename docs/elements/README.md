# Graphite chrome elements

Reference pages for the Graphite window chrome. Each element is a layout in `graphite-core`, computed in design pixels for any renderer, and drawn cell for cell by a Ratatui widget in `graphite-tui` and a lunatui widget in `graphite-lunatui`. The small widgets at the end exist only in `graphite-lunatui`. Each page gives the inputs, the tokens each state uses, what the hit test returns, how an agent drives the element and where it cannot yet, and the tests behind each claim. [STANDARD.md](STANDARD.md) says what a page holds and how it is checked.

| Page | What it is |
|---|---|
| [Tabs bar](tabs-bar.md) | The top bar: space selector, tab chips, new tab and command field. |
| [Side rail](side-rail.md) | One row of space chips and `+ New space`. |
| [Sidebar](sidebar.md) | The column of spaces and tabs with badges, scroll and footer actions. |
| [Pane chrome](pane-chrome.md) | A pane's border and title row with its status. |
| [Legend](legend.md) | Key hints packed along the bottom. |
| [Picker](picker.md) | The theme picker panel. |
| [Status dot](status-dot.md) | One status dot. |
| [Chip](chip.md) | A tab-like pill with a dot and a label. |
| [Badge](badge.md) | A count in a status-colored pill. |

Not elements, and so not here: the shared geometry constants in `graphite-core` (such as `TABS_BAR_H` and `SIDEBAR_W`), the cell mapping in each widget crate (`CellMetrics`, `CELL_W`, `CELL_H` and `SCALE_MILLI`), and the interaction state styles of the `states` feature. The web components have their own reference in [`web/ui/docs`](../../web/ui/docs/index.md).
