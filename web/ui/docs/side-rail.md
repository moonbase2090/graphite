# Side rail

The app's primary navigation: a column of links with the current one marked.

## Facts

| Fact | Value |
|---|---|
| Export | `sideRail` |
| Import | `@moonbase2090/graphite-ui` |
| Source | `web/ui/navigation.js` |
| Markup | `<nav class="gr-side-rail" aria-label="Primary">` holding one link per item |
| Classes | `.gr-side-rail`, `.gr-rail-link` |
| Role | navigation, named "Primary", holding links |
| Agent actions | click |
| State | the app: which item is current |
| Dioxus | `SideRail` |
| Checked at | 0.1.8 |

## When to use

Use it once per page for the top-level places of the app. For a list of rooms or other places that the app opens without a page load, use the [room list](room-list.md). For an action, use a [button](button.md).

## Quick start

```js
import { sideRail } from "@moonbase2090/graphite-ui";

const items = [
  { id: "home", label: "Home", href: "#home" },
  { id: "rooms", label: "Rooms", href: "#rooms" },
];
document.body.append(sideRail(items, "rooms"));
```

## Options

| Option | Default | Effect |
|---|---|---|
| `items` | required | The destinations, in display order. Each is a `NavigationItem`: `id`, `label` and `href`. |
| `currentId` | required | The `id` of the current destination. Its link gets `aria-current="page"`. |

Each `NavigationItem` has an `id` compared with `currentId`, a `label` shown as the link text, and an `href` the link goes to. The rail needs `href` on every item.

## Appearance and states

`sideRail` returns `nav.gr-side-rail` with one `a.gr-rail-link` per item.

| Part or state | How it looks | Tokens |
|---|---|---|
| Rail | A column with a small gap between links. | `--gr-space-1` |
| Link | Muted ink, no underline, at least the target height, with `--gr-space-1` and `--gr-space-2` padding. | `--gr-ink-muted`, `--gr-target`, `--gr-space-1`, `--gr-space-2` |
| Current link | Full ink on the raised surface, with a 3px accent bar at the inline start. | `--gr-ink`, `--gr-accent`, `--gr-surface-raised` |
| Keyboard focus | A 2px accent outline. | `--gr-accent` |

The rail sets the current state once, when it is built. To move it, the app builds the rail again with the new `currentId`.

## Layout

The rail is a flex column as wide as its container; each link fills the width. The rail has no collapsed state of its own: an app that collapses it hides or narrows the container, and can use the `rail-collapse` and `rail-expand` [icons](icon.md) on its toggle. Many items make the rail taller; it does not scroll on its own.

## Input and events

The rail adds no listener. A click on a link follows its `href` as any link does. The app owns which item is current, and routes on the page load or the URL change that the link causes.

## Named control and agent

An agent finds the rail by role `navigation` and the name `Primary`, then a destination by role `link` and its `label`. The current link reports `aria-current="page"`. The agent clicks a link; the browser follows its `href`.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| An agent reads and follows the rail | The links are listed in order, the current one has `aria-current="page"`, and a click follows its `href`. | `agent: side rail` |
| The current item | Its link, and only its link, gets `aria-current="page"`. | `component behavior mismatch` |
| An item with no `href` | The link gets the relative URL `undefined`. Every rail item needs `href`. | no test yet |
| A `currentId` that matches no item | No link is marked current. | no test yet |
| Two rails on one page | Both are named "Primary", so an agent cannot tell them apart by name. Use one rail per page. | no test yet |

## Related

- [Room list](room-list.md)
- [Icon](icon.md)
- [Web UI design](../../../docs/web-ui-design.md)
- [Index](index.md)

## Verified by

- `web/ui/tests/contracts.cjs`: `agent: side rail`
- `web/ui/tests/contracts.cjs`: `component behavior mismatch`
