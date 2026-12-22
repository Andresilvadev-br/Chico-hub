// Abre o aplicativo instalado, conversa com o WebView2 dele e fotografa a janela real.
import { spawn } from "node:child_process";
import { createRequire } from "node:module";
const require = createRequire(new URL("../../apps/desktop/package.json", import.meta.url));
const { chromium } = require("playwright-core");
const [exe, out] = process.argv.slice(2);
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const bad = [];
for (const scale of [1, 1.25, 1.5, 1.75, 2]) {
  const app = spawn(exe, [], { env: { ...process.env, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=9222 --force-device-scale-factor=${scale}` } });
  let browser;
  for (let i = 0; i < 60 && !browser; i++) {
    await wait(500);
    browser = await chromium.connectOverCDP("http://127.0.0.1:9222").catch(() => null);
  }
  if (!browser) throw new Error("o WebView2 não abriu");
  const page = browser.contexts()[0].pages()[0];
  page.on("pageerror", (e) => bad.push(`${scale}: ${e.message}`));
  await page.waitForSelector("main > *", { timeout: 20000 });
  const names = await page.$$eval("nav [data-page]", (b) => b.map((x) => x.dataset.page));
  if (!names.length) names.push("home");
  for (const n of names) {
    await page.click(`nav [data-page="${n}"]`).catch(() => {});
    await wait(700);
    const r = await page.evaluate(() => ({ w: innerWidth, h: innerHeight, dpr: devicePixelRatio, over: document.documentElement.scrollWidth > innerWidth, text: document.querySelector("main")?.innerText.length ?? 0 }));
    if (r.over || !r.text) bad.push(`${n} em ${scale}: ${JSON.stringify(r)}`);
    await page.screenshot({ path: `${out}/nativo-${n}-${scale * 100}.png` });
  }
  console.log(`ok: janela nativa a ${scale * 100}%, ${names.length} páginas`);
  await browser.close().catch(() => {});
  app.kill();
  await wait(1500);
}
if (bad.length) { console.error(bad.join("\n")); process.exit(1); }
