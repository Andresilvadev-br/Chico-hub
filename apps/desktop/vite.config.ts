import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig, type Plugin } from "vite";

const umx = (p: string) => fileURLToPath(new URL(`../../vendor/ultra-motion-x/${p}`, import.meta.url));

/** Só em desenvolvimento: repassa fotos listadas no catálogo, com cache em disco fora do repositório. */
function photos(): Plugin {
  const dir = fileURLToPath(new URL("./node_modules/.cache/photos/", import.meta.url));
  return {
    name: "photos",
    apply: "serve",
    configureServer(s) {
      s.middlewares.use("/photo", async (req, res) => {
        const u = new URL(req.url!, "http://x").searchParams.get("u") ?? "";
        const list = readFileSync(new URL("../../catalog/photos.json", import.meta.url), "utf8");
        if (!list.includes(JSON.stringify(u))) return void res.writeHead(403).end();
        const f = dir + createHash("sha256").update(u).digest("hex");
        if (!existsSync(f)) {
          const r = await fetch(u, { headers: { accept: "image/webp,image/png,image/jpeg" } }).catch(() => null);
          if (!r?.ok) return void res.writeHead(502).end();
          mkdirSync(dir, { recursive: true });
          writeFileSync(f, Buffer.from(await r.arrayBuffer()));
        }
        res.end(readFileSync(f));
      });
    },
  };
}

export default defineConfig({
  plugins: [svelte(), photos()],
  resolve: { alias: { "@ultra-motion-x/web": umx("web/index.js"), "@ultra-motion-x/svelte": umx("svelte/index.js") } },
  clearScreen: false,
  server: { port: 1420, strictPort: true, fs: { allow: ["../.."] } },
  build: { target: "chrome120", assetsInlineLimit: 0, chunkSizeWarningLimit: 800 },
});
