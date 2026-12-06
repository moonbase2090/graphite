/**
 * A destination in a rail or a room list.
 *
 * @typedef {object} NavigationItem
 * @property {string} id Stable identifier, compared with the current id.
 * @property {string} label Text shown for the destination.
 * @property {string} [href] Link target. `sideRail` needs it; `roomList` uses `#` when it is missing.
 */

/**
 * Render a compact rail from labeled navigation items.
 *
 * Returns a `nav.gr-side-rail` named "Primary" with one `a.gr-rail-link` per
 * item. The link whose id equals `currentId` gets `aria-current="page"`.
 *
 * @param {NavigationItem[]} items Destinations in display order.
 * @param {string} currentId Id of the current destination.
 * @returns {HTMLElement} The new `nav` element.
 * @example
 * document.body.append(sideRail([{ id: "home", label: "Home", href: "/" }], "home"));
 */
export function sideRail(items, currentId) {
  const nav = document.createElement("nav");
  nav.className = "gr-side-rail";
  nav.setAttribute("aria-label", "Primary");
  for (const item of items) {
    const link = document.createElement("a");
    link.className = "gr-rail-link";
    link.href = item.href;
    link.textContent = item.label;
    if (item.id === currentId) link.setAttribute("aria-current", "page");
    nav.append(link);
  }
  return nav;
}

/**
 * Render accessible room navigation with an explicit current location.
 *
 * Returns a `ul.gr-room-list` with one `li` per room holding an
 * `a.gr-room-link`. The link whose id equals `currentId` gets
 * `aria-current="page"`. When `onSelect` is given, a click is cancelled and
 * passes the room to it, so the app can navigate without a page load.
 *
 * @param {NavigationItem[]} rooms Rooms in display order.
 * @param {string} currentId Id of the current room.
 * @param {(room: NavigationItem) => void} [onSelect] Called with the clicked room; the default link action is prevented.
 * @returns {HTMLUListElement} The new list element.
 * @example
 * roomList(rooms, "general", room => openRoom(room.id));
 */
export function roomList(rooms, currentId, onSelect) {
  const list = document.createElement("ul");
  list.className = "gr-room-list";
  for (const room of rooms) {
    const row = document.createElement("li");
    const link = document.createElement("a");
    link.className = "gr-room-link";
    link.href = room.href || "#";
    link.textContent = room.label;
    if (room.id === currentId) link.setAttribute("aria-current", "page");
    if (onSelect) link.addEventListener("click", event => { event.preventDefault(); onSelect(room); });
    row.append(link);
    list.append(row);
  }
  return list;
}
