const http = require("node:http");
const fs = require("node:fs");
const path = require("node:path");
const { trackCoverage } = require("./browser-coverage.cjs");

const { chromium } = require(process.argv[2]);
const root = path.resolve(__dirname, "../../..");
const types = { ".css": "text/css", ".js": "text/javascript", ".html": "text/html" };
const server = http.createServer((request, response) => {
  const pathname = new URL(request.url, "http://localhost").pathname;
  const file = path.resolve(root, `.${pathname}`);
  if (!file.startsWith(`${root}${path.sep}`)) { response.writeHead(403).end(); return; }
  response.setHeader("content-type", types[path.extname(file)] || "text/plain");
  fs.createReadStream(file).on("error", () => response.writeHead(404).end()).pipe(response);
});

function valueFor(selector, role) {
  const escaped = selector.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const match = new RegExp(`${escaped}\\s*\\{[^}]*--gr-${role}:\\s*([^;]+);`).exec(tokens);
  if (!match) throw new Error(`No --gr-${role} for ${selector}`);
  return match[1].trim();
}

const tokens = fs.readFileSync(path.join(root, "web/tokens/graphite-tokens.css"), "utf8");
const catalog = fs.readFileSync(path.join(__dirname, "../theme-catalog.js"), "utf8");
const bootstrap = fs.readFileSync(path.join(__dirname, "../theme-bootstrap.js"), "utf8");
const catalogIds = [...catalog.matchAll(/\["([a-z0-9-]+)",\s*"[^"]+"\]/g)].map(([, id]) => id);
const bootstrapIds = /const themes = (\[[^;]+\]);/.exec(bootstrap)?.[1];
if (!bootstrapIds || JSON.stringify(catalogIds) !== JSON.stringify(JSON.parse(bootstrapIds))) {
  throw new Error("theme-bootstrap.js theme IDs must stay aligned with theme-catalog.js");
}

(async () => {
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const browser = await chromium.launch({ headless: true });
  const writeCoverage = trackCoverage(browser, root);
  try {
    const port = server.address().port;
    let failures = 0;
    for (const system of ["light", "dark"]) {
      for (const theme of [null, "graphite", "indigo", "forest-mint"]) {
        for (const scheme of [null, "light", "dark"]) {
          const page = await browser.newPage({ colorScheme: system });
          const attrs = `${theme ? ` data-theme="${theme}"` : ""}${scheme ? ` data-scheme="${scheme}"` : ""}`;
          await page.setContent(`<html${attrs}><head><style>${tokens}</style></head><body></body></html>`);
          const actual = (await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue("--gr-surface"))).trim();
          const effective = scheme || system;
          const selector = theme
            ? `:root[data-theme="${theme}"]${effective === "light" ? "[data-scheme=\"light\"]" : ""}`
            : `:root:not([data-theme])${effective === "light" ? "[data-scheme=\"light\"]" : ""}`;
          const expected = valueFor(selector, "surface");
          if (actual !== expected) {
            console.error(`theme=${theme || "unset"}, scheme=${scheme || "system"}, system=${system}: ${actual} != ${expected}`);
            failures++;
          }
          await page.close();
        }
      }
    }

    const delayedGallery = await browser.newPage({ colorScheme: "dark" });
    await delayedGallery.addInitScript(() => {
      localStorage.setItem("graphite.gallery.theme", JSON.stringify({ theme: "forest-mint", scheme: "light" }));
      new PerformanceObserver(entries => {
        for (const entry of entries.getEntries()) {
          if (entry.name === "first-contentful-paint") {
            window.__firstPaintTheme = document.documentElement.dataset.theme;
            window.__firstPaintScheme = document.documentElement.dataset.scheme;
          }
        }
      }).observe({ type: "paint", buffered: true });
    });
    await delayedGallery.route("**/web/ui/theme-bootstrap.js", async route => {
      await new Promise(resolve => setTimeout(resolve, 500));
      await route.continue();
    });
    await delayedGallery.route("**/web/ui/gallery.js", async route => {
      await new Promise(resolve => setTimeout(resolve, 900));
      await route.continue();
    });
    await delayedGallery.goto(`http://127.0.0.1:${port}/web/ui/gallery.html`);
    const firstPaintTheme = await delayedGallery.evaluate(() => [window.__firstPaintTheme, window.__firstPaintScheme]);
    if (firstPaintTheme[0] !== "forest-mint" || firstPaintTheme[1] !== "light") {
      console.error("gallery first paint did not use saved theme", firstPaintTheme);
      failures++;
    }
    await delayedGallery.close();

    const page = await browser.newPage();
    await page.goto(`http://127.0.0.1:${port}/web/ui/README.md`);
    await page.addStyleTag({ content: tokens });
    await page.evaluate(async () => {
      const { field } = await import("/web/ui/field.js");
      const input = document.createElement("input");
      document.body.replaceChildren(field({ id: "email", label: "Email", control: input, help: "Enter a work address." }));
    });
    const session = await page.context().newCDPSession(page);
    const tree = async () => session.send("Accessibility.getFullAXTree").then(({ nodes }) => nodes.find(node => node.role?.value === "textbox"));
    let node = await tree();
    if (node.name?.value !== "Email" || node.description?.value !== "Enter a work address.") { console.error("default field AX mismatch", node.name?.value, node.description?.value); failures++; }
    await page.evaluate(async () => {
      const { field } = await import("/web/ui/field.js");
      const input = document.createElement("input");
      document.body.replaceChildren(field({ id: "email", label: "Email", control: input, help: "Enter a work address.", error: "Use a company address." }));
    });
    node = await tree();
    if (node.name?.value !== "Email" || node.description?.value !== "Enter a work address. Use a company address.") { console.error("invalid field AX mismatch", node.name?.value, node.description?.value); failures++; }

    const behavior = await page.evaluate(async () => {
      const { confirmDialog, icon, initializeTheme, roomList, sideRail, themeMenu } = await import("/web/ui/index.js");
      const store = new Map();
      const storage = { getItem: key => store.get(key) || null, setItem: (key, value) => store.set(key, value) };
      initializeTheme("legacy-theme", "indigo", { getItem: () => "forest-mint" });
      const legacyApplied = document.documentElement.dataset.theme === "forest-mint";
      const oldMenu = themeMenu({ storageKey: "old-key", storage: { getItem: () => "mono-sand" } });
      const oldValueSelected = oldMenu.querySelector('input[name="gr-theme"][value="mono-sand"]').checked;
      initializeTheme("invalid", "bogus", { getItem: () => JSON.stringify({ theme: "not-a-theme", scheme: "light" }) });
      const invalidChoiceFallback = document.documentElement.dataset.theme === "graphite" && document.documentElement.dataset.scheme === "light";
      const menu = themeMenu({ storageKey: "app.theme", storage });
      document.body.replaceChildren(menu);
      const radio = menu.querySelector('input[value="forest-mint"]');
      radio.checked = true;
      radio.dispatchEvent(new Event("change", { bubbles: true }));
      const dark = menu.querySelector('input[name="gr-scheme"][value="dark"]');
      dark.checked = true;
      dark.dispatchEvent(new Event("change", { bubbles: true }));
      menu.open = true;
      menu.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
      const rail = sideRail([{ id: "home", label: "Home", href: "/" }], "home");
      const rooms = roomList([{ id: "general", label: "General", href: "/general" }], "general");
      const svg = icon("rail-collapse");
      const dialog = confirmDialog("Continue?", () => { window.__confirmed = true; }, { confirmLabel: "Confirm" });
      return { theme: document.documentElement.dataset.theme, scheme: document.documentElement.dataset.scheme, saved: store.get("app.theme"), menuClosed: !menu.open,
        currentRail: rail.querySelector('[aria-current="page"]')?.textContent,
        currentRoom: rooms.querySelector('[aria-current="page"]')?.textContent,
        iconHidden: svg.getAttribute("aria-hidden"), dialogLabel: dialog.getAttribute("aria-labelledby"), legacyApplied, oldValueSelected, invalidChoiceFallback };
    });
    if (behavior.theme !== "forest-mint" || behavior.scheme !== "dark" || behavior.saved !== '{"theme":"forest-mint","scheme":"dark"}' || !behavior.menuClosed ||
        behavior.currentRail !== "Home" || behavior.currentRoom !== "General" || behavior.iconHidden !== "true" || !behavior.dialogLabel || !behavior.legacyApplied || !behavior.oldValueSelected || !behavior.invalidChoiceFallback) { console.error("component behavior mismatch", behavior); failures++; }
    await page.getByRole("button", { name: "Confirm" }).click();
    await page.locator("dialog").waitFor({ state: "detached" });
    const remainingDialogs = await page.locator("dialog").count();
    const confirmed = await page.evaluate(() => window.__confirmed);
    if (remainingDialogs !== 0 || !confirmed) { console.error("dialog did not confirm and close", { remainingDialogs, confirmed, state: await page.locator("dialog").evaluate(d => ({ open: d.open, value: d.returnValue, html: d.outerHTML })) }); failures++; }

    const edges = await page.evaluate(async () => {
      const { button, field, icon, initializeTheme, roomList, themeMenu } = await import("/web/ui/index.js");
      const thrown = run => { try { run(); return null; } catch (error) { return error instanceof TypeError ? error.message : String(error); } };
      const input = document.createElement("input");
      input.setAttribute("aria-describedby", "stale");
      input.setAttribute("aria-invalid", "true");
      field({ id: "plain", label: "Plain", control: input });
      const select = document.createElement("select");
      field({ id: "pick", label: "Pick", control: select });
      const selected = [];
      const rooms = roomList([{ id: "a", label: "A" }, { id: "b", label: "B", href: "/b" }], "b", room => selected.push(room.id));
      document.body.replaceChildren(rooms);
      const first = rooms.querySelector("a");
      const click = new MouseEvent("click", { bubbles: true, cancelable: true });
      first.dispatchEvent(click);
      initializeTheme("broken", "mono-sand", { getItem: () => { throw new Error("denied"); } });
      const brokenStorageTheme = document.documentElement.dataset.theme;
      const brokenStorageScheme = document.documentElement.dataset.scheme ?? null;
      const menu = themeMenu({ storageKey: "outside", storage: null });
      const outside = document.createElement("p");
      document.body.replaceChildren(menu, outside);
      menu.open = true;
      outside.click();
      const outsideClosed = !menu.open;
      for (const value of ["dark", "system"]) {
        const radio = menu.querySelector(`input[name="gr-scheme"][value="${value}"]`);
        radio.checked = true;
        radio.dispatchEvent(new Event("change", { bubbles: true }));
      }
      const systemScheme = document.documentElement.dataset.scheme ?? null;
      return {
        variant: thrown(() => button("X", null, "link")),
        icon: thrown(() => icon("nope")),
        missing: thrown(() => field({ id: "x", label: "X" })),
        describedBy: input.getAttribute("aria-describedby"),
        invalid: input.getAttribute("aria-invalid"),
        selectClass: select.className,
        firstHref: first.getAttribute("href"),
        selected, prevented: click.defaultPrevented,
        brokenStorageTheme, brokenStorageScheme, outsideClosed, systemScheme,
      };
    });
    const expectedEdges = {
      variant: "Unknown button variant: link",
      icon: "Unknown Graphite icon: nope",
      missing: "id, label, and control are required",
      describedBy: null, invalid: null, selectClass: "gr-select", firstHref: "#",
      selected: ["a"], prevented: true,
      brokenStorageTheme: "mono-sand", brokenStorageScheme: null, outsideClosed: true, systemScheme: null,
    };
    if (JSON.stringify(edges) !== JSON.stringify(expectedEdges)) { console.error("component edge mismatch", edges); failures++; }

    // An agent drives each component through the accessibility tree, by role and accessible name,
    // the way a person uses what they see. Each check below is named on that component's page.
    const agent = await browser.newPage();
    await agent.goto(`http://127.0.0.1:${port}/web/ui/README.md`);
    await agent.addStyleTag({ content: tokens });
    await agent.evaluate(async () => {
      const ui = await import("/web/ui/index.js");
      window.__events = [];
      const save = ui.button("Save", () => window.__events.push("save"), "primary");
      save.prepend(ui.icon("paperclip"));
      const remove = ui.button("Delete", () => ui.confirmDialog("Delete this room?", () => window.__events.push("deleted"), { confirmLabel: "Delete" }), "danger");
      const pick = document.createElement("select");
      pick.append(new Option("One", "one"), new Option("Two", "two"));
      document.body.replaceChildren(
        save, remove,
        ui.field({ id: "email", label: "Email", control: document.createElement("input"), error: "Use a company address." }),
        ui.field({ id: "pick", label: "Pick", control: pick }),
        ui.sideRail([{ id: "home", label: "Home", href: "#home" }, { id: "rooms", label: "Rooms", href: "#rooms" }], "rooms"),
        ui.roomList([{ id: "general", label: "General" }, { id: "random", label: "Random" }], "general", room => window.__events.push(`room:${room.id}`)),
        ui.themeMenu({ storageKey: "agent.theme", storage: null }),
      );
    });
    const events = () => agent.evaluate(() => window.__events.splice(0));
    const agentFail = (label, detail) => { console.error(label, detail); failures++; };
    // A component that breaks fails its own check within the timeout; the pass goes on to the next one.
    agent.setDefaultTimeout(5000);
    const step = async (label, run) => { try { await run(); } catch (error) { agentFail(label, error.message.split("\n")[0]); } };

    await step("agent: button", async () => {
      await agent.getByRole("button", { name: "Save", exact: true }).click();
      const imgs = await agent.getByRole("img").count();
      const saveEvents = await events();
      if (JSON.stringify(saveEvents) !== '["save"]' || imgs !== 0) agentFail("agent: button", { saveEvents, imgs });
    });

    await step("agent: field", async () => {
      const email = agent.getByRole("textbox", { name: "Email" });
      await email.fill("ada@example.com");
      await agent.getByRole("combobox", { name: "Pick" }).selectOption({ label: "Two" });
      const fieldState = await agent.evaluate(() => ({ email: document.querySelector("#email").value, invalid: document.querySelector("#email").getAttribute("aria-invalid"), pick: document.querySelector("#pick").value }));
      if (JSON.stringify(fieldState) !== '{"email":"ada@example.com","invalid":"true","pick":"two"}') agentFail("agent: field", fieldState);
    });

    await step("agent: confirm dialog", async () => {
      await agent.getByRole("button", { name: "Delete" }).click();
      const dialog = agent.getByRole("dialog", { name: "Delete this room?" });
      // A role query stops matching once the dialog closes; the element leaves the DOM in its close event, after the choice is handled.
      const removed = () => agent.waitForFunction(() => !document.querySelector("dialog"));
      await dialog.waitFor();
      const focusedOnOpen = await agent.evaluate(() => document.activeElement.textContent);
      await agent.keyboard.press("Escape");
      await removed();
      const afterEscape = await events();
      await agent.getByRole("button", { name: "Delete" }).click();
      await dialog.getByRole("button", { name: "Cancel" }).click();
      await removed();
      const afterCancel = await events();
      await agent.getByRole("button", { name: "Delete" }).click();
      await dialog.getByRole("button", { name: "Delete" }).click();
      await removed();
      const afterConfirm = await events();
      const dialogState = { focusedOnOpen, afterEscape, afterCancel, afterConfirm };
      if (JSON.stringify(dialogState) !== '{"focusedOnOpen":"Cancel","afterEscape":[],"afterCancel":[],"afterConfirm":["deleted"]}') agentFail("agent: confirm dialog", dialogState);
    });

    await step("agent: side rail", async () => {
      const rail = agent.getByRole("navigation", { name: "Primary" });
      const railState = {
        links: await rail.getByRole("link").allTextContents(),
        current: await rail.getByRole("link", { name: "Rooms" }).getAttribute("aria-current"),
        other: await rail.getByRole("link", { name: "Home" }).getAttribute("aria-current"),
      };
      await rail.getByRole("link", { name: "Home" }).click();
      railState.hash = await agent.evaluate(() => location.hash);
      if (JSON.stringify(railState) !== '{"links":["Home","Rooms"],"current":"page","other":null,"hash":"#home"}') agentFail("agent: side rail", railState);
    });

    await step("agent: room list", async () => {
      const rooms = agent.getByRole("list");
      const roomState = {
        current: await rooms.getByRole("link", { name: "General" }).getAttribute("aria-current"),
        listName: await rooms.evaluate(list => list.getAttribute("aria-label") ?? list.getAttribute("aria-labelledby")),
      };
      const hashBefore = await agent.evaluate(() => location.hash);
      await rooms.getByRole("link", { name: "Random" }).click();
      roomState.events = await events();
      roomState.currentAfter = await rooms.locator('[aria-current="page"]').allTextContents();
      await rooms.getByRole("link", { name: "General" }).press("Enter");
      roomState.enter = await events();
      roomState.hashKept = await agent.evaluate(before => location.hash === before, hashBefore);
      if (JSON.stringify(roomState) !== '{"current":"page","listName":null,"events":["room:random"],"currentAfter":["General"],"enter":["room:general"],"hashKept":true}') agentFail("agent: room list", roomState);
    });

    await step("agent: theme menu", async () => {
      const opener = agent.getByText("Theme", { exact: true }).first();
      await opener.click();
      const themes = agent.getByRole("group", { name: "Theme" });
      await themes.getByRole("radio", { name: "Forest Mint" }).check();
      await agent.getByRole("group", { name: "Color scheme" }).getByRole("radio", { name: "Dark" }).check();
      const menuState = {
        radios: await themes.getByRole("radio").count(),
        fallback: await themes.getByRole("radio", { name: "Indigo (default)" }).count(),
        theme: await agent.evaluate(() => document.documentElement.dataset.theme),
        scheme: await agent.evaluate(() => document.documentElement.dataset.scheme),
      };
      await agent.keyboard.press("Escape");
      menuState.open = await agent.locator("details.gr-theme-menu").evaluate(menu => menu.open);
      if (JSON.stringify(menuState) !== '{"radios":11,"fallback":1,"theme":"forest-mint","scheme":"dark","open":false}') agentFail("agent: theme menu", menuState);
    });
    await agent.close();

    // Every Quick start snippet of the reference pages runs without an error and puts something in the page,
    // with the package name mapped to these modules.
    const docs = path.join(root, "web/ui/docs");
    const entries = JSON.parse(fs.readFileSync(path.join(root, "web/ui/package.json"), "utf8")).exports;
    const specifier = name => `http://127.0.0.1:${port}/web/ui/${entries[name === "@moonbase2090/graphite-ui" ? "." : `./${name.split("/").pop()}`].slice(2)}`;
    let snippets = 0;
    for (const file of fs.readdirSync(docs).filter(name => name.endsWith(".md")).sort()) {
      const quickStart = /^## Quick start\n([\s\S]*?)^## /m.exec(fs.readFileSync(path.join(docs, file), "utf8"));
      for (const [, code] of quickStart ? quickStart[1].matchAll(/^```js\n([\s\S]*?)^```$/gm) : []) {
        snippets += 1;
        const snippetPage = await browser.newPage();
        const errors = [];
        snippetPage.on("pageerror", error => errors.push(error.message));
        await snippetPage.goto(`http://127.0.0.1:${port}/web/ui/README.md`);
        const source = code.replace(/from "(@moonbase2090\/graphite-ui[^"]*)"/g, (_, name) => `from "${specifier(name)}"`);
        await snippetPage.evaluate(async source => {
          document.body.replaceChildren();
          const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
          try { await import(url); } finally { URL.revokeObjectURL(url); }
        }, source).catch(error => errors.push(error.message.split("\n")[0]));
        const built = await snippetPage.evaluate(() => document.body.childNodes.length);
        if (errors.length || !built) { console.error(`quick start in ${file} failed`, { errors, built }); failures++; }
        await snippetPage.close();
      }
    }
    if (snippets < 8) { console.error(`quick start snippets: found ${snippets}, expected at least 8`); failures++; }

    const legacyGallery = await browser.newPage({ colorScheme: "dark" });
    // Stub the gallery module so only the blocking bootstrap sets the theme.
    await legacyGallery.route("**/web/ui/gallery.js", route => route.fulfill({ contentType: "text/javascript", body: "" }));
    await legacyGallery.addInitScript(() => {
      if (!sessionStorage.getItem("seeded")) {
        sessionStorage.setItem("seeded", "1");
        localStorage.setItem("graphite.gallery.theme", "mono-sand");
      }
    });
    await legacyGallery.goto(`http://127.0.0.1:${port}/web/ui/gallery.html`);
    const legacy = await legacyGallery.evaluate(() => [document.documentElement.dataset.theme, document.documentElement.dataset.scheme ?? null]);
    await legacyGallery.evaluate(() => localStorage.setItem("graphite.gallery.theme", "{\"theme\":\"retired\"}"));
    await legacyGallery.reload();
    const retired = await legacyGallery.evaluate(() => [document.documentElement.dataset.theme, document.documentElement.dataset.scheme ?? null]);
    if (JSON.stringify([legacy, retired]) !== JSON.stringify([["mono-sand", null], ["graphite", null]])) {
      console.error("gallery bootstrap fallback mismatch", { legacy, retired }); failures++;
    }
    await legacyGallery.close();

    const shotDir = process.env.GRAPHITE_GALLERY_SHOTS;
    if (shotDir) fs.mkdirSync(shotDir, { recursive: true });
    for (const [scheme, theme] of [["dark", "graphite"], ["light", "forest-mint"]]) {
      const gallery = await browser.newPage({ colorScheme: scheme, viewport: { width: 1280, height: 900 } });
      const pageErrors = [];
      gallery.on("pageerror", error => pageErrors.push(error.message));
      await gallery.addInitScript(({ theme, scheme }) => localStorage.setItem("graphite.gallery.theme", JSON.stringify({ theme, scheme })), { theme, scheme });
      await gallery.goto(`http://127.0.0.1:${port}/web/ui/gallery.html`);
      await gallery.getByRole("heading", { name: "Shared controls" }).waitFor();
      if (pageErrors.length) { console.error("gallery page errors", pageErrors); failures++; }
      if (shotDir) await gallery.screenshot({ path: path.join(shotDir, `graphite-ui-${theme}-${scheme}.png`), fullPage: true });
      await gallery.close();
    }
    await writeCoverage();
    await browser.close();
    if (failures) process.exitCode = 1;
    else console.log("Theme matrix (24 cases), pre-paint bootstrap, field AX name/description, the agent pass over every component, and every Quick start snippet passed.");
  } finally {
    // Close the browser on a thrown error too, or its process keeps this script running.
    await browser.close().catch(() => {});
    server.close();
  }
})().catch(error => { console.error(error); process.exitCode = 1; server.close(); });
