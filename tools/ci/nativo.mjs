// Abre o aplicativo instalado, conversa com o WebView2 dele e fotografa a janela real.
import { execSync, spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(new URL("../../apps/desktop/package.json", import.meta.url));
const { chromium } = require("playwright-core");
const [exe, out] = process.argv.slice(2);
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const bad = [];
// O WebView2 ignora a variável de ambiente quando o programa roda elevado, como no GitHub; a política do Windows vale sempre.
const POLICY = "HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge\\WebView2\\AdditionalBrowserArguments";
const flags = (v) => execSync(`reg add "${POLICY}" /v chico-hub.exe /t REG_SZ /d "${v}" /f`);
for (const scale of [1, 1.25, 1.5, 1.75, 2]) {
  flags(`--remote-debugging-port=9222 --force-device-scale-factor=${scale}`);
  const app = spawn(exe, []);
  let browser;
  for (let i = 0; i < 60 && !browser; i++) {
    await wait(500);
    browser = await chromium.connectOverCDP("http://127.0.0.1:9222").catch(() => null);
  }
  if (!browser) {
    const sh = (c) => { try { return execSync(c, { encoding: "utf8" }); } catch (e) { return String(e.message); } };
    console.log("saiu com", app.exitCode, app.signalCode);
    console.log(readFileSync(`${process.env.LOCALAPPDATA}/br.chicohub.desktop/chico-hub.log`, "utf8").slice(-3000));
    console.log(sh('powershell -NoProfile -Command "Get-CimInstance Win32_Process | Where-Object { $_.Name -match \'chico|msedgewebview2\' } | ForEach-Object { $_.ProcessId; $_.CommandLine }"'));
    console.log(sh("netstat -ano | findstr LISTENING | findstr 922"));
    console.log(sh('reg query "HKLM\\SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" /v pv'));
    throw new Error("o WebView2 não abriu");
  }
  // A porta responde antes de a janela existir.
  let page;
  for (let i = 0; i < 40 && !page; i++) {
    page = browser.contexts().flatMap((c) => c.pages()).find((p) => !p.url().startsWith("devtools"));
    if (!page) await wait(500);
  }
  if (!page) throw new Error("a janela não apareceu em 20 s");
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
    // Prova visível no próprio registro da execução, sem baixar o artefato.
    if (scale === 1 || n === "home") {
      const jpg = await page.screenshot({ type: "jpeg", quality: 45, scale: "css" });
      console.log(`::group::imagem ${n}-${scale * 100}\nJPG ${n}-${scale * 100} ${jpg.toString("base64")}\n::endgroup::`);
    }
  }
  console.log(`ok: janela nativa a ${scale * 100}%, ${names.length} páginas`);
  await browser.close().catch(() => {});
  app.kill();
  await wait(1500);
}
execSync(`reg delete "${POLICY}" /v chico-hub.exe /f`);
if (bad.length) { console.error(bad.join("\n")); process.exit(1); }
