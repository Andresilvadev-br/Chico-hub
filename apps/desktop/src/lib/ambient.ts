/** Luz ambiente única do aplicativo: desliza e muda de cor junto com o que está em destaque. */
import { gsap, motion } from "./motion.svelte.ts";

let layers: HTMLElement[] = [];
let front = 0;
let color = "";
export const neutral = "#5f7fc4";

export function lamp(root: HTMLElement) {
  layers = [...root.children] as HTMLElement[];
  gsap.set(layers, { xPercent: -50, yPercent: -50, x: innerWidth / 2, y: innerHeight * 0.3 });
  return { destroy: () => (layers = []) };
}
/** Posição em fração da janela; `power` de 0 a 1. */
export function light(o: { x: number; y: number; size?: number; color?: string; power?: number }) {
  if (!layers.length) return;
  const to = { x: o.x * innerWidth, y: o.y * innerHeight, scale: o.size ?? 1, duration: motion.d(0.8), ease: "out" };
  const c = o.color ?? neutral;
  if (c !== color) {
    // Troca de cor é uma troca de camadas: só opacidade, sem repintar o degradê a cada quadro.
    const old = layers[front]!;
    front ^= 1;
    const now = layers[front]!;
    now.style.setProperty("--c", (color = c));
    gsap.to(old, { opacity: 0, duration: motion.d(0.8) });
    gsap.set(now, { x: gsap.getProperty(old, "x"), y: gsap.getProperty(old, "y"), scale: gsap.getProperty(old, "scale") });
  }
  gsap.to(layers[front]!, { ...to, opacity: o.power ?? 0.5 });
}
/** Luz atrás de um elemento já posicionado. */
export function lightOn(el: Element, c?: string, power = 0.6) {
  const r = el.getBoundingClientRect();
  light({ x: (r.left + r.width / 2) / innerWidth, y: (r.top + r.height / 2) / innerHeight, size: Math.min(1.5, Math.max(0.6, (Math.max(r.width, r.height) * 1.5) / 900)), color: c, power });
}
