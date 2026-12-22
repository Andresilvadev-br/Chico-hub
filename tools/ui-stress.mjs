// Uso pesado: cliques sem pausa, trocas de tela interrompidas, janela mudando de tamanho, aparelhos entrando e saindo.
// Falha se houver erro, travamento ou crescimento de memória. Uso: node tools/ui-stress.mjs [nivel] [segundos], com `npm run dev` aberto.
import { createRequire } from "node:module";
const require = createRequire(new URL("../apps/desktop/package.json", import.meta.url));
const load = () => { try { return createRequire("/")("playwright"); } catch { return require("playwright-core"); } };
const { chromium } = load();
const [level = "high", secs = "40"] = process.argv.slice(2);
const args = level === "eco" ? [] : ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"];
const browser = await chromium.launch({ args });
const page = await browser.newPage({ viewport: { width: 1440, height: 860 } });
const cdp = await page.context().newCDPSession(page);
const bad = [];
page.on("pageerror", (e) => bad.push(`erro: ${e.message.slice(0, 300)}`));
page.on("console", (m) => { if (m.type() === "error" && !/403|404|Failed to load/.test(m.text())) bad.push(`console: ${m.text().slice(0, 300)}`); });
const PAGES = ["home", "audio", "lighting", "battery", "profiles", "drivers", "diag", "compat", "settings"];
const wait = (ms) => page.waitForTimeout(ms);
const alive = async (where) => {
  const t = Date.now();
  const ok = await Promise.race([page.evaluate(() => 1), new Promise((r) => setTimeout(() => r(0), 8000))]);
  if (!ok) { console.log(`TRAVOU em ${where}`); process.exit(1); }
  return Date.now() - t;
};
const nav = (n) => page.evaluate((n) => document.querySelector(`nav [data-page=${n}]`).click(), n);
const pick = (a) => a[Math.floor(Math.random() * a.length)];
async function measure() {
  await nav("home"); await wait(2500);
  for (let i = 0; i < 3; i++) await cdp.send("HeapProfiler.collectGarbage");
  await cdp.send("Performance.enable");
  const m = Object.fromEntries((await cdp.send("Performance.getMetrics")).metrics.map((x) => [x.name, x.value]));
  const own = await page.evaluate(() => ({ telas: document.querySelectorAll("main .view").length, voando: document.querySelectorAll(".fly").length, canvas: document.querySelectorAll("canvas").length, tweens: window.gsap.globalTimeline.getChildren(true, true, true).length }));
  return { mb: +(m.JSHeapUsedSize / 1e6).toFixed(1), nos: m.Nodes, ouvintes: m.JSEventListeners, ...own };
}
const acts = {
  async paginas() { for (let i = 0; i < 8; i++) { await nav(pick(PAGES)); await wait(pick([0, 20, 90, 200])); } },
  async vaievolta() { await nav("home"); await wait(250); for (let i = 0; i < 4; i++) { await page.evaluate((k) => { const h = document.querySelectorAll("main .view:not([inert]) article .hit"); (h[k % h.length] ?? document.querySelector("nav [data-page=home]")).click(); }, i * 3); await wait(pick([30, 150, 500])); await nav("home"); await wait(pick([20, 120, 400])); } },
  async mouse() { await nav("home"); await wait(200); for (let i = 0; i < 14; i++) await page.mouse.move(100 + Math.random() * 1200, 120 + Math.random() * 600); await page.mouse.click(260, 300); await wait(300); },
  async tamanho() { for (const [w, h] of [[900, 620], [1920, 1080], [1280, 720], [1440, 860]]) { await page.setViewportSize({ width: w, height: h }); await nav(pick(PAGES)); await wait(70); } },
  async aparelhos() { await nav(pick(["home", "battery", "lighting"])); for (let i = 0; i < 4; i++) { const id = await page.evaluate(() => { const c = [...document.querySelectorAll("main .view:not([inert]) [data-art]")].map((x) => x.dataset.art); return c[Math.floor(Math.random() * c.length)]; }); if (!id) break; await page.evaluate((id) => window.amostra.tirar(id), id); await wait(pick([20, 160])); await page.evaluate((id) => window.amostra.por(id), id); await wait(pick([20, 200])); } },
  async minimizar() { await nav(pick(PAGES)); await page.evaluate(() => window.amostra.minimizar(true)); await wait(150); await nav(pick(PAGES)); await page.evaluate(() => window.amostra.minimizar(false)); await wait(100); },
  async ajustes() { await nav("settings"); await wait(220); for (let i = 0; i < 6; i++) await page.evaluate((k) => { const b = document.querySelectorAll("main .view:not([inert]) .seg button, main .view:not([inert]) .sw button"); b[k % b.length]?.click(); }, i); await page.evaluate((l) => { const b = [...document.querySelectorAll("main .view:not([inert]) .seg button")]; b.find((x) => x.textContent === "Completas")?.click(); b.find((x) => x.textContent === l)?.click(); }, { eco: "Econômico", balanced: "Equilibrado", high: "Alto", ultra: "Ultra" }[level]); },
};
await page.goto(`http://localhost:1420/?nivel=${level}`);
await page.waitForSelector("article .hit");
await wait(4000);
// Uma volta completa antes de medir, para as fotos e os módulos já estarem em memória.
for (const n of PAGES) { await nav(n); await wait(400); }
for (const f of Object.values(acts)) await f();
let slow = 0, rounds = 0;
const work = async (ms) => { const end = Date.now() + ms; while (Date.now() < end) for (const [n, f] of Object.entries(acts)) { await f(); slow = Math.max(slow, await alive(n)); rounds++; } return measure(); };
// A memória das primeiras voltas é aquecimento; vazamento é o que continua crescendo depois.
const before = await work(+secs * 400);
const after = await work(+secs * 600);
console.log(level, `${rounds} sequências; pior resposta ${slow} ms`);
console.log("antes ", JSON.stringify(before));
console.log("depois", JSON.stringify(after));
if (after.telas !== 1 || after.voando) bad.push("sobraram telas ou imagens em voo");
if (after.mb > before.mb * 1.35 + 4) bad.push(`memória cresceu de ${before.mb} para ${after.mb} MB`);
if (after.nos > before.nos * 1.5 + 500) bad.push(`elementos cresceram de ${before.nos} para ${after.nos}`);
for (const b of new Set(bad)) console.log("FALHA", b);
await browser.close();
process.exit(bad.length ? 1 : 0);
