// Render SVG files to PNG with the cached headless Chromium, to look at them.
//   node site/check/svgshot.cjs OUT_DIR file1.svg file2.svg ...
const path = require("path");
const fs = require("fs");
const { chromium } = require(process.env.PLAYWRIGHT_CORE || "playwright-core");

(async () => {
  const [out, ...files] = process.argv.slice(2);
  fs.mkdirSync(out, { recursive: true });
  const browser = await chromium.launch();
  const page = await browser.newPage({ viewport: { width: 1000, height: 800 } });
  for (const f of files) {
    await page.goto("file://" + path.resolve(f));
    const el = await page.$("svg");
    const png = path.join(out, path.basename(f).replace(/\.svg$/, ".png"));
    await el.screenshot({ path: png });
    console.log(png);
  }
  await browser.close();
})();
