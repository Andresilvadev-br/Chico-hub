// Lista os textos marcados com tr("…") no Rust e t("…") na interface que não têm tradução para o inglês.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
const root = new URL("..", import.meta.url).pathname.replace(/^\/([A-Z]:)/, "$1");
const files = (d) => readdirSync(d, { withFileTypes: true }).flatMap((f) => (f.name === "node_modules" || f.name === "target" ? [] : f.isDirectory() ? files(join(d, f.name)) : [join(d, f.name)]));
const src = readFileSync(join(root, "apps/desktop/src/lib/en.ts"), "utf8");
const en = new Set([...src.matchAll(/^\s*("(?:[^"\\]|\\.)*"):/gm)].map((m) => JSON.parse(m[1])));
const miss = new Set();
const add = (raw) => { const s = JSON.parse(raw.replace(/\\\n\s*/g, "")); if (/\p{L}{2}/u.test(s) && !en.has(s)) miss.add(s); };
for (const f of files(join(root, "crates"))) if (f.endsWith(".rs")) for (const m of readFileSync(f, "utf8").matchAll(/\btr\(\s*("(?:[^"\\]|\\.)*")/g)) add(m[1]);
for (const f of files(join(root, "apps/desktop/src"))) {
  if (!/\.(svelte|ts)$/.test(f) || /sample|en\.ts/.test(f)) continue;
  for (const m of readFileSync(f, "utf8").matchAll(/\bt\(("(?:[^"\\]|\\.)*")/g)) add(m[1]);
  for (const m of readFileSync(f, "utf8").matchAll(/\bt\([^()"]*\? ("(?:[^"\\]|\\.)*") : ("(?:[^"\\]|\\.)*")/g)) { add(m[1]); add(m[2]); }
}
for (const m of readFileSync(join(root, "catalog/catalog.json"), "utf8").matchAll(/"notice": ("(?:[^"\\]|\\.)*")/g)) add(m[1]);
for (const m of readFileSync(join(root, "catalog/devices.json"), "utf8").matchAll(/"note": ("(?:[^"\\]|\\.)*")/g)) add(m[1]);
for (const s of miss) console.log(JSON.stringify(s));
process.exit(miss.size ? 1 : 0);
