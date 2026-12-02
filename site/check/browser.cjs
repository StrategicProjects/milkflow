// Open every page of the built site in headless Chromium.
//
//   node site/check/browser.cjs site/dist SHOTS_DIR [PORT]
//
// - every page of every language (/pt/, /en/, /es/, /fr/; LANGS of
//   site/src/util.mjs, or the env LANGS=pt,fr) over http://127.0.0.1:PORT (a
//   `python3 -m http.server` started here on the dist folder), at desktop
//   (1200 px) and phone (390 px) widths: full-page screenshots, console
//   errors, page errors, failed loads and any request that leaves the site;
//   the redirect of the root page, over file:// too;
// - the playground, in every language (desktop and phone alternately): it
//   starts with the figure in the page's language, the WebAssembly loads,
//   the figure appears, and every
//   control (k, mu, filter and its parameter, represent, theme, palette,
//   stroke, directions, one colour per direction, corners and radius, place
//   shape, language, lines, line width, max_categories, the aggregation
//   level, the schematic switch) changes the SVG; the interactive page shows in its iframe.
// Uses the playwright-core already in the npm cache and its cached
// browser; installs nothing.
const path = require("path");
const fs = require("fs");
const { spawn } = require("child_process");
const PW =
  process.env.PLAYWRIGHT_CORE || "playwright-core";
const { chromium } = require(PW);

const dist = path.resolve(process.argv[2] || "site/dist");
const shots = path.resolve(process.argv[3] || "shots");
const port = Number(process.argv[4] || 8765);
const pages = (process.env.PAGES || "index,pipeline,styles,lines,filters,gallery,reference,rust,javascript,python,r,playground,limits").split(",");
let LANGS = []; // set in main(), from site/src/util.mjs
const sizes = [
  { name: "desktop", width: 1200, height: 900 },
  { name: "phone", width: 390, height: 844, isMobile: true, deviceScaleFactor: 2 },
];

const problems = [];
const note = (where, what) => problems.push(`${where}: ${what}`);

function watch(page, where, allowed) {
  page.on("console", (m) => {
    // (The graphics driver's own messages when a map is photographed are not the site's.)
    if (m.type() === "warning" && m.text().includes("GL Driver Message")) return;
    if (m.type() === "error" || m.type() === "warning") note(where, `console ${m.type()}: ${m.text()}`);
  });
  page.on("pageerror", (e) => note(where, `page error: ${e.message}`));
  page.on("requestfailed", (r) => note(where, `failed ${r.url()} (${r.failure() && r.failure().errorText})`));
  page.on("request", (r) => {
    const u = r.url();
    if (!allowed(u)) note(where, `request outside the site: ${u}`);
  });
}

async function main() {
  const util = await import(path.join(__dirname, "..", "src", "util.mjs"));
  LANGS = process.env.LANGS ? process.env.LANGS.split(",") : util.LANGS;
  for (const l of LANGS) if (!util.LANGS.includes(l)) throw new Error(`unknown language ${l}`);
  fs.mkdirSync(shots, { recursive: true });
  const browser = await chromium.launch();
  const server = spawn("python3", ["-m", "http.server", String(port), "--bind", "127.0.0.1"], { cwd: dist, stdio: "ignore" });
  await new Promise((r) => setTimeout(r, 900));
  try {
    await run(browser);
  } finally {
    server.kill();
  }
  await browser.close();

  if (problems.length) {
    console.error(problems.join("\n"));
    console.error(`browser: ${problems.length} problem(s)`);
    process.exit(1);
  }
  console.log(`browser: ${pages.length * LANGS.length * sizes.length} page views (${LANGS.join(", ")}), no console error, no request outside the site; screenshots in ${shots}`);
}

async function run(browser) {
  const site = `http://127.0.0.1:${port}/`;
  // The map pages of the gallery (in an iframe) load MapLibre GL and a base map.
  const mapHosts = ["https://unpkg.com/maplibre-gl@", "https://tiles.openfreemap.org/"];
  const local = (u) => mapHosts.some((h) => u.startsWith(h)) || u.startsWith(site) || u.startsWith("file://" + dist) || u.startsWith("data:") || u.startsWith("blob:") || u.startsWith("about:");

  for (const size of sizes) {
    const ctx = await browser.newContext({
      viewport: { width: size.width, height: size.height },
      isMobile: !!size.isMobile,
      deviceScaleFactor: size.deviceScaleFactor || 1,
    });
    for (const lang of LANGS) {
      for (const p of pages) {
        const page = await ctx.newPage();
        const where = `${lang}/${p}.html @${size.name}`;
        watch(page, where, local);
        await page.goto(`${site}${lang}/${p}.html`, { waitUntil: "load" });
        // Lazy figures: scroll to the end so that all of them load.
        await page.evaluate(async () => {
          for (let y = 0; y < document.body.scrollHeight; y += 700) {
            window.scrollTo(0, y);
            await new Promise((r) => setTimeout(r, 30));
          }
          window.scrollTo(0, 0);
        });
        await page.waitForLoadState("networkidle").catch(() => {});
        await page.waitForTimeout(p === "playground" ? 2500 : 150);
        // Horizontal overflow of the page itself (wide tables scroll inside their box).
        const over = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
        if (over > 1) note(where, `page scrolls sideways by ${over}px`);
        const broken = await page.evaluate(() =>
          Array.from(document.images).filter((i) => i.complete && i.naturalWidth === 0 && i.getAttribute("src")).map((i) => i.getAttribute("src")),
        );
        for (const b of broken) if (p !== "playground") note(where, `image did not load: ${b}`);
        // Duplicate ids.
        const dup = await page.evaluate(() => {
          const seen = new Set();
          const d = [];
          for (const e of document.querySelectorAll("[id]")) {
            if (seen.has(e.id)) d.push(e.id);
            else seen.add(e.id);
          }
          return d;
        });
        if (dup.length) note(where, `duplicate ids: ${dup.slice(0, 5).join(", ")}`);
        await page.screenshot({ path: path.join(shots, `${lang}-${p}-${size.name}.png`), fullPage: true });
        await page.close();
      }
    }
    // The root page opens in the reader's language, English when the
    // site does not have it.
    for (const [locale, to] of [["pt-BR", "pt"], ["en-US", "en"], ["es-MX", "es"], ["fr-FR", "fr"], ["de-DE", "en"]]) {
      const lctx = await ctx.browser().newContext({ locale, viewport: size });
      const page = await lctx.newPage();
      watch(page, `index.html @${size.name}`, local);
      await page.goto(`file://${dist}/index.html`);
      await page
        .waitForURL(new RegExp(`${to}/index\\.html$`), { timeout: 5000 })
        .catch(() => note("index.html", `${locale}: no redirect to ${to}/`));
      await lctx.close();
    }
    await ctx.close();
  }

  // Keyboard: the tabs of the home page.
  {
    const ctx = await browser.newContext({ viewport: { width: 1280, height: 900 } });
    const page = await ctx.newPage();
    await page.goto(`file://${dist}/pt/index.html`);
    await page.focus("#install-tab-rust");
    await page.keyboard.press("ArrowRight");
    const sel = await page.evaluate(() => [document.activeElement.id, document.getElementById("install-js").hidden, document.getElementById("install-rust").hidden]);
    if (sel[0] !== "install-tab-js" || sel[1] !== false || sel[2] !== true) note("pt/index.html", `tabs with keyboard: ${JSON.stringify(sel)}`);
    else console.log("tabs: arrow key moves focus and shows the panel");
    await ctx.close();
  }

  // The playground.
  {
    for (const [i, lang] of LANGS.entries()) {
      const size = sizes[i % sizes.length];
      const ctx = await browser.newContext({ viewport: { width: size.width, height: size.height }, isMobile: !!size.isMobile, deviceScaleFactor: size.deviceScaleFactor || 1 });
      const page = await ctx.newPage();
      const where = `http ${lang}/playground.html @${size.name}`;
      watch(page, where, local);
      await page.goto(`http://127.0.0.1:${port}/${lang}/playground.html`);
      const runs = async (n) => page.waitForFunction((n) => Number(document.getElementById("pg").dataset.runs || 0) >= n, n, { timeout: 30000 });
      const hash = () => page.evaluate(() => [document.getElementById("pg-geo").dataset.hash, document.getElementById("pg-esq-fig").hidden, document.getElementById("pg-esq").dataset.hash]);
      await runs(1);
      const figLang = await page.inputValue("#pg-lang");
      if (figLang !== lang) note(where, `the figure's language starts as ${figLang}, not the page's`);
      const h0 = await hash();
      const status = await page.textContent("#pg-status");
      console.log(`${where}: ${status.trim()}`);
      if (!h0[0]) note(where, "no figure after loading");
      if (h0[1]) note(where, "no schematic figure for the city");
      await page.screenshot({ path: path.join(shots, `${lang}-playground-served-${size.name}.png`), fullPage: true });

      const sel = (id, v) => async () => page.selectOption(id, v);
      const num = (id, v) => async () => page.fill(id, v).then(() => page.dispatchEvent(id, "change"));
      const steps = [
        ["k = 1", num("#pg-k", "1")],
        ["mu = 32", async () => page.$eval("#pg-mu", (e) => { e.value = "11"; e.dispatchEvent(new Event("change")); })],
        ["theme = dark", sel("#pg-theme", "dark")],
        ["palette = green", sel("#pg-palette", "green")],
        ["stroke = rails", sel("#pg-stroke", "rails")],
        ["stroke = solid", sel("#pg-stroke", "solid")],
        ["directions = split", sel("#pg-directions", "split")],
        ["one colour per direction", async () => page.click("#pg-dircol")],
        ["directions = sum", sel("#pg-directions", "sum")],
        ["corners = mitre", sel("#pg-corners", "mitre")],
        ["corners = smooth", sel("#pg-corners", "smooth")],
        ["corner radius = 40", num("#pg-radius", "40")],
        ["places = square", sel("#pg-shape", "square")],
        ["lang toggled", sel("#pg-lang", LANGS[(i + 1) % LANGS.length] === lang ? "pt" : LANGS[(i + 1) % LANGS.length])],
        ["filter = dominant", sel("#pg-filter", "dominant")],
        ["represent = design", sel("#pg-represent", "design")],
        ["filter = disparity", sel("#pg-filter", "disparity")],
        ["alpha = 0.3", num("#pg-param", "0.3")],
        ["filter = share", sel("#pg-filter", "share")],
        ["group = regiao (a level of groups)", sel("#pg-group", "regiao")],
        ["group = bairro", sel("#pg-group", "bairro")],
        ["schematic off", async () => page.click("#pg-schematic")],
      ];
      let n = 1;
      let prev = h0;
      const go = async (name, act, mustChange = true) => {
        await act();
        n++;
        await runs(n);
        const h = await hash();
        const changed = h[0] !== prev[0] || h[1] !== prev[1] || h[2] !== prev[2];
        const err = await page.evaluate(() => document.getElementById("pg-status").classList.contains("error"));
        console.log(`  ${name}: figure ${changed ? "changed" : "DID NOT CHANGE"}${err ? " (ERROR)" : ""}`);
        if (err) note(where, `${name}: ${await page.textContent("#pg-status")}`);
        if (mustChange && !changed) note(where, `${name} did not change the figure`);
        prev = h;
      };
      for (const [name, act] of steps) await go(name, act);
      // The example with categories: the lines mode and its controls.
      await page.selectOption("#pg-example", "linhas");
      n++;
      await runs(n);
      prev = await hash();
      console.log(`  example linhas: ${(await page.textContent("#pg-lines-note")).trim()}`);
      for (const [name, act] of [
        ["line width = flow", sel("#pg-linewidth", "flow")],
        ["max_categories = 2", num("#pg-maxcat", "2")],
        ["lines = off", sel("#pg-lines", "off")],
        ["lines = auto", sel("#pg-lines", "auto")],
      ])
        await go(name, act);
      // The interactive page in its iframe.
      await page.click("#pg-html");
      n++;
      await runs(n);
      await page.waitForTimeout(1500);
      const frame = page.frames().find((f) => f !== page.mainFrame());
      const inner = frame ? await frame.evaluate(() => [document.querySelectorAll("svg").length, document.querySelectorAll("[data-seg]").length, document.title]) : null;
      console.log(`  interactive page: ${JSON.stringify(inner)}`);
      if (!inner || !inner[0] || !inner[1]) note(where, "the interactive page did not show its figure in the iframe");
      await page.screenshot({ path: path.join(shots, `${lang}-playground-served-html-${size.name}.png`), fullPage: true });
      await page.click("#pg-html");
      n++;
      await runs(n);
      // Another example and an invalid input.
      await page.selectOption("#pg-example", "rmr");
      n++;
      await runs(n);
      console.log(`  example rmr: ${(await page.textContent("#pg-honesty")).trim()}`);
      await page.fill("#pg-input", '{"nodes":[{"id":"a","x":0,"y":0}],"flows":[{"origin":"a","destination":"zz","value":1}]}');
      await page.click("#pg-run");
      await page.waitForFunction(() => document.getElementById("pg-status").classList.contains("error"), null, { timeout: 10000 });
      console.log(`  invalid input: ${(await page.textContent("#pg-status")).trim()}`);
      await page.screenshot({ path: path.join(shots, `${lang}-playground-served-after-${size.name}.png`), fullPage: false });
      await ctx.close();
    }
  }
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
