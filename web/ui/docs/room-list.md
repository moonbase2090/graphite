# Room list

A list of rooms as links, with the current room marked, that can hand each pick to the app instead of loading a page.

## Facts

| Fact | Value |
|---|---|
| Export | `roomList` |
| Import | `@moonbase2090/graphite-ui` |
| Source | `web/ui/navigation.js` |
| Markup | `<ul class="gr-room-list">` with one `<li>` and link per room |
| Classes | `.gr-room-list`, `.gr-room-link` |
| Role | list of links |
| Agent actions | click |
| State | the app: which room is current |
| Dioxus | `RoomList` |
| Checked at | 0.1.8 |

## When to use

Use it for a set of rooms, channels or documents the app opens in place. For the top-level places of the app, use the [side rail](side-rail.md).

## Quick start

```js
import { roomList } from "@moonbase2090/graphite-ui";

const rooms = [{ id: "general", label: "General" }, { id: "random", label: "Random" }];
const heading = document.createElement("h2");
heading.id = "rooms-heading";
heading.textContent = "Rooms";
const list = roomList(rooms, "general", room => { heading.textContent = `Rooms: ${room.label}`; });
list.setAttribute("aria-labelledby", "rooms-heading");
document.body.append(heading, list);
```

## Options

| Option | Default | Effect |
|---|---|---|
| `rooms` | required | The rooms, in display order. Each is a `NavigationItem`: `id`, `label` and an optional `href`. |
| `currentId` | required | The `id` of the current room. Its link gets `aria-current="page"`. |
| `onSelect` | none | Called with the clicked room. When given, the click's default action is prevented, so the link does not navigate. |

Each `NavigationItem` has an `id` compared with `currentId`, a `label` shown as the link text, and an `href`. A room with no `href` links to `#`.

## Appearance and states

`roomList` returns `ul.gr-room-list` with no bullets, one `li` per room, each holding an `a.gr-room-link`.

| Part or state | How it looks | Tokens |
|---|---|---|
| List | A grid with a small gap, no bullets, margin or padding. | `--gr-space-1` |
| Link | Muted ink, no underline, at least the target height, with `--gr-space-1` and `--gr-space-2` padding. | `--gr-ink-muted`, `--gr-target`, `--gr-space-1`, `--gr-space-2` |
| Current link | Full ink on the raised surface, with a 3px accent bar at the inline start. | `--gr-ink`, `--gr-accent`, `--gr-surface-raised` |
| Keyboard focus | A 2px accent outline. | `--gr-accent` |

The list sets the current state once, when it is built. A pick does not move it: the app builds the list again with the new `currentId`.

## Layout

The list is a one-column grid as wide as its container; each link fills its row. A long label wraps. Many rooms make the list taller; it does not scroll on its own, so the app puts it in a scrolling container.

## Input and events

With `onSelect`, each link listens to `click`, prevents the default and calls `onSelect(room)`. Enter on a focused link fires the same click. Without `onSelect` the links follow their `href`. The app owns the current room.

## Named control and agent

An agent finds the list by role `list`, and a room by role `link` and its `label`. The current room reports `aria-current="page"`. The list has no name of its own; give it one with `aria-labelledby` or `aria-label`, as the Quick start does, so an agent can tell it from other lists. The agent clicks a room; with `onSelect` the app gets the room and the URL does not change.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| An agent picks a room with `onSelect` set | `onSelect` gets that room, the URL does not change, and the current mark stays where it was until the app rebuilds the list. | `agent: room list` |
| The list's name | It has none unless the app adds one. | `agent: room list` |
| A room with no `href` | Its link goes to `#`. | `component edge mismatch` |
| A click with `onSelect` set | The default action is prevented and `onSelect` gets the room. | `component edge mismatch` |
| The current room | Its link gets `aria-current="page"`. | `component behavior mismatch` |
| A `currentId` that matches no room | No link is marked current. | no test yet |

## Related

- [Side rail](side-rail.md)
- [Web UI design](../../../docs/web-ui-design.md)
- [Index](index.md)

## Verified by

- `web/ui/tests/contracts.cjs`: `agent: room list`
- `web/ui/tests/contracts.cjs`: `component edge mismatch`
- `web/ui/tests/contracts.cjs`: `component behavior mismatch`
