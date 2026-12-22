import { tick } from "svelte";
import { lightOn } from "./ambient.ts";
import { D, Flip, gsap, motion, play, stop } from "./motion.svelte.ts";
import { toneOf } from "./photo.ts";
import { app, type Page } from "./state.svelte.ts";

/** Aparelho em voo entre duas telas. Existe um só, e uma nova navegação o reaproveita de onde estiver. */
let fly: { id: string; el: HTMLElement; to: HTMLElement | null } | null = null;
let turn = 0;

const art = (id: string) => document.querySelector<HTMLElement>(`main .view:not([inert]) [data-art="${CSS.escape(id)}"]`);

/** Retângulo que a imagem realmente ocupa dentro da caixa (`object-fit: contain`). */
function rect(box: HTMLElement) {
  const r = box.getBoundingClientRect();
  const i = box.querySelector("img");
  const k = i?.naturalWidth ? i.naturalWidth / i.naturalHeight : r.width / r.height;
  const w = Math.min(r.width, r.height * k);
  const h = w / k;
  return { left: r.left + (r.width - w) / 2, top: r.top + (r.height - h) / 2, width: w, height: h };
}
const put = (el: HTMLElement, r: ReturnType<typeof rect>) => Object.assign(el.style, { left: `${r.left}px`, top: `${r.top}px`, width: `${r.width}px`, height: `${r.height}px` });

function lift(id: string, from: HTMLElement) {
  const img = from.querySelector(".art");
  if (!img?.querySelector("img")?.naturalWidth) return null;
  const el = document.createElement("div");
  el.className = "fly";
  el.append(img.cloneNode(true));
  put(el, rect(from));
  document.body.append(el);
  return { id, el, to: null };
}
async function land() {
  const f = fly;
  if (!f) return;
  // A imagem de destino só aparece decodificada; senão haveria um quadro vazio.
  await f.to?.querySelector("img")?.decode().catch(() => {});
  if (fly !== f) return;
  f.to?.removeAttribute("data-flying");
  fly = null;
  requestAnimationFrame(() => f.el.remove());
}

/** Troca de tela. Com um aparelho em comum, a imagem dele atravessa de uma para a outra. */
export async function go(p: Page) {
  const now = app.page;
  if (now.name === p.name && (p.name !== "device" || (now as { id: string }).id === p.id)) {
    app.page = p;
    return;
  }
  const mine = ++turn;
  const id = p.name === "device" ? p.id : now.name === "device" && p.name === "home" ? now.id : null;
  stop("fly");
  if (fly && fly.id !== id) { fly.to?.removeAttribute("data-flying"); fly.el.remove(); fly = null; }
  if (id && !fly && !motion.off) {
    const from = art(id);
    if (from) fly = lift(id, from);
  }
  app.page = p;
  await tick();
  if (mine !== turn) return;
  const to = id && fly ? art(id) : null;
  if (!fly) return;
  if (!to) { fly.el.remove(); fly = null; return; }
  const f = fly;
  f.to = to;
  to.dataset.flying = "";
  // Mede depois de a tela nova assentar o próprio leiaute.
  await new Promise((r) => requestAnimationFrame(r));
  if (mine !== turn || fly !== f) return;
  const state = Flip.getState(f.el);
  gsap.set(f.el, { clearProps: "transform" });
  put(f.el, rect(to));
  lightOn(to, toneOf(app.devices.find((d) => d.id === id)));
  play("fly", (tl) => tl.add(Flip.from(state, { scale: true, duration: D.product, ease: "move" })), 2, () => void land());
}
