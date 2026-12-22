// Percorre todas as telas e estados em 8 resoluções × 5 escalas e procura corte, sobreposição e rolagem horizontal.
// Uso: node tools/ui-audit.mjs <pasta das imagens> [filtro] [parte/total], com `npm run dev` aberto em apps/desktop.
import { mkdirSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(new URL("../apps/desktop/package.json", import.meta.url));
const load = () => { try { return createRequire("/")("playwright"); } catch { return require("playwright-core"); } };
const { chromium } = load();
const [out = "auditoria", only = "", shard = "0/1"] = process.argv.slice(2);
const [mine, parts] = shard.split("/").map(Number);
mkdirSync(out, { recursive: true });
const RES = [[1280, 720], [1366, 768], [1440, 900], [1600, 900], [1920, 1080], [2560, 1440], [3440, 1440], [3840, 2160]];
const SCALE = [1, 1.25, 1.5, 1.75, 2];
const PAGES = ["home", "audio", "lighting", "battery", "profiles", "drivers", "diag", "compat", "settings"];

function inspect() {
  const bad = new Set();
  const say = (k, e) => bad.add(`${k}: ${e.textContent.trim().slice(0, 45)}`);
  if (document.documentElement.scrollWidth > innerWidth) {
    const out = [...document.querySelectorAll("body *")].filter((e) => e.getBoundingClientRect().right > innerWidth + 1).map((e) => e.className?.baseVal ?? e.className);
    bad.add(`rolagem horizontal: ${out.slice(-2)}`);
  }
  for (const e of document.querySelectorAll("main .view:not([inert]) .scroll")) if (e.scrollWidth > e.clientWidth + 1) bad.add("conteúdo escapa para o lado");
  const top = document.querySelector("dialog[open]") ?? document.body;
  const texts = [];
  for (const e of top.querySelectorAll("*")) {
    const node = [...e.childNodes].find((x) => x.nodeType === 3 && x.textContent.trim());
    if (!node || e.closest(".sr, svg, select, table.sr, [inert]") || !e.checkVisibility({ opacityProperty: true })) continue;
    const s = getComputedStyle(e);
    if (e.scrollWidth > e.clientWidth + 1 && s.overflowX === "hidden" && s.textOverflow !== "ellipsis") say("cortado", e);
    if (/^H[1-3]$/.test(e.tagName) && e.scrollWidth > e.clientWidth + 1 && s.overflowX === "hidden") say("título abreviado", e);
    if (e.closest("main .card") && e.closest("main .card").clientWidth > 2600 && e.closest(".cols")) say("esticado", e);
    const r = document.createRange();
    r.selectNodeContents(node);
    for (const q of r.getClientRects()) {
      if (q.width < 1) continue;
      // Parte visível: recorta pelos ancestrais que rolam. Recorte sem rolagem é defeito.
      let [l, t, w, h] = [q.left, q.top, q.right, q.bottom], cut = false;
      for (let p = e; p && p !== document.body; p = p.parentElement) {
        const ps = getComputedStyle(p), b = p.getBoundingClientRect();
        if (ps.overflowX !== "visible") {
          if (/hidden|clip/.test(ps.overflowX) && ps.textOverflow !== "ellipsis" && (w > b.right + 1.5 || l < b.left - 1.5)) cut = true;
          l = Math.max(l, b.left); w = Math.min(w, b.right);
        }
        if (ps.overflowY !== "visible") { t = Math.max(t, b.top); h = Math.min(h, b.bottom); }
        if (ps.position === "fixed" || p.tagName === "DIALOG") break;
      }
      if (h - t < 4) continue; // rolado para fora
      if (cut) say("recortado", e);
      if (w > innerWidth + 1 || l < -1) say("fora da janela", e);
      if (w - l < 2) continue;
      const hit = document.elementFromPoint((l + w) / 2, (t + h) / 2);
      if (hit?.closest("[role=listbox], .tip, .toast") !== e.closest("[role=listbox], .tip, .toast")) continue; // atrás de um menu aberto
      texts.push([{ left: l, top: t, right: w, bottom: h }, e]);
    }
  }
  for (let i = 0; i < texts.length; i++) for (let j = i + 1; j < texts.length; j++) {
    const [a, x] = texts[i], [b, y] = texts[j];
    if (x === y || x.contains(y) || y.contains(x) || !x.closest("[role=listbox], .tip, .toast") !== !y.closest("[role=listbox], .tip, .toast")) continue;
    const w = Math.min(a.right, b.right) - Math.max(a.left, b.left), h = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
    if (w > 3 && h > 5) say("sobreposto", x), say("sobre", y);
  }
  for (const i of document.images) if (i.complete && !i.naturalWidth) bad.add("imagem quebrada");
  return [...bad];
}

const browser = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
let views = 0;
const found = new Map();
// As fotos vêm uma vez só da rede; a versão grande não muda o leiaute e fica de fora.
const photos = new Map();
async function photo(route) {
  const u = route.request().url();
  if (u.includes("2400")) return route.abort();
  if (!photos.has(u)) photos.set(u, route.fetch().then(async (r) => ({ status: r.status(), contentType: r.headers()["content-type"], body: await r.body() })));
  await route.fulfill(await photos.get(u)).catch(() => {});
}
async function run([W, H], scale) {
  const [w, h] = [Math.round(W / scale), Math.round(H / scale)];
  const tag = `${W}x${H}-${scale * 100}`;
  const ctx = await browser.newContext({ viewport: { width: w, height: h }, deviceScaleFactor: scale });
  const p = await ctx.newPage();
  p.setDefaultTimeout(8000);
  await p.route("**/photo?*", photo);
  const note = (state, l) => { for (const x of l) { const k = `${state} | ${x}`; found.set(k, [...(found.get(k) ?? []), tag]); } };
  p.on("pageerror", (e) => note("erro", [e.message]));
  const look = async (state, ms = 650) => {
    await p.waitForTimeout(ms);
    views++;
    let bad = await p.evaluate(inspect);
    // Movimento de entrada ainda em curso não é defeito: só conta o que continua errado depois de assentar.
    if (bad.length) { await p.waitForTimeout(700); const again = await p.evaluate(inspect); bad = bad.filter((x) => again.includes(x)); }
    note(state, bad);
    if (scale === 1 || (W === 1920 && scale === 1.5) || (W === 1280 && scale === 2)) await p.screenshot({ path: `${out}/${tag}-${state}.png`, scale: "css" });
  };
  const step = async (state, f) => { try { await f(); } catch (e) { note(state, [`não abriu: ${e.message.split("\n")[0]}`]); } };
  await p.goto("http://localhost:1420/?atualizar");
  await p.waitForSelector("main > *");
  for (const n of PAGES) await step(n, async () => { await p.click(`nav [data-page=${n}]`); await look(n); });
  await step("diag", async () => {
    await p.click("nav [data-page=diag]");
    for (const [i, n] of [[1, "teclado"], [2, "controle"], [3, "som"], [4, "aparelhos"]]) { await p.click(`main [role=tab] >> nth=${i}`); await look(`diag-${n}`, 100); }
  });
  await step("fabricantes", async () => { await p.click("nav [data-page=drivers]"); await p.click("main .more"); await look("drivers-todos", 200); });
  await step("aparelho", async () => { await p.click("nav [data-page=home]"); await p.waitForTimeout(600); await p.click('article .hit[aria-label*="SUPERLIGHT"]'); await look("aparelho", 1000); });
  await step("aparelho-3d", async () => {
    await p.click('main .view:not([inert]) .zoom button:has-text("Girar em 3D")'); await p.waitForSelector("main .m3 .tools button:enabled", { timeout: 30000 }); await look("aparelho-3d", 1200);
    await p.click('main .m3 button:has-text("Separar")'); await look("aparelho-3d-aberto", 1100); await p.click('main .zoom button:has-text("Ver a foto")');
  });
  await step("aplicar", async () => { await p.click("main .seg button >> nth=1"); await look("aparelho-alterado", 200); });
  await step("monitor", async () => {
    await p.click("nav [data-page=home]"); await p.waitForTimeout(700); await p.click('article .hit[aria-label*="24G2"]'); await look("monitor", 1000);
    await p.click('main [role=radio]:has-text("144 Hz")'); await p.click(".apply .btn.primary"); await look("monitor-confirmar", 700); await p.click("dialog .btn.primary"); await p.waitForTimeout(300);
  });
  await step("teclado", async () => { await p.click("nav [data-page=home]"); await p.waitForTimeout(700); await p.click('article .hit[aria-label*="Q1"]'); await look("aparelho-teclado", 1100); });
  await step("menu", async () => { await p.click("header .profile button"); await look("menu-perfil", 250); await p.keyboard.press("Escape"); });
  await step("atualizar", async () => { await p.click("header .upd"); await look("dialogo-atualizar", 250); await p.click("dialog .btn.quiet"); });
  await step("claro", async () => {
    await p.click("nav [data-page=settings]");
    await p.click("main .seg [role=radio] >> nth=1");
    if (w >= 900) await p.click("header button >> nth=0").catch(() => {});
    for (const n of ["home", "audio", "battery", "compat"]) { await p.click(`nav [data-page=${n}]`); await look(`claro-${n}`); }
  });
  await p.goto("http://localhost:1420/?aparelho=Delux|M900 Pro|mouse||white");
  await step("sem-leitura", async () => {
    await p.click("article .hit"); await look("aparelho-sem-leitura", 1000);
    await p.click('main [role=radio]:has-text("2 mm")'); await look("aparelho-sem-leitura-alterado", 400);
    await p.click("main .apply .btn.primary"); await look("aparelho-sem-leitura-enviado", 900);
  });
  await p.goto("http://localhost:1420/?vazio");
  await step("vazio", async () => { await p.waitForSelector("main > *"); for (const n of ["home", "lighting", "battery", "drivers"]) { await p.click(`nav [data-page=${n}]`); await look(`vazio-${n}`); } });
  await ctx.close();
}
const jobs = RES.flatMap((r) => SCALE.map((s) => [r, s])).filter(([r, s]) => `${r.join("x")}-${s * 100}`.includes(only)).filter((_, i) => i % parts === mine);
await Promise.all(Array.from({ length: 2 }, async () => { for (let j; (j = jobs.shift()); ) await run(...j); }));
await browser.close();
for (const [k, t] of found) console.log(`${k}  [${t.length}: ${t.slice(0, 5).join(", ")}]`);
console.log(`${views} telas conferidas, ${found.size} problemas distintos`);
process.exit(found.size ? 1 : 0);
