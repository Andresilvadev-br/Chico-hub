/** Entrada e saída de cada tela. Cada uma tem a própria direção; nenhuma bloqueia o uso. */
import { light } from "./ambient.ts";
import { D, gsap, motion, reveal, rise } from "./motion.svelte.ts";
import type { PageName } from "./state.svelte.ts";

type Name = PageName | "device";
/** Posição da luz ambiente por tela. */
const LAMP: Record<Name, Parameters<typeof light>[0]> = {
  home: { x: 0.5, y: 0.1, size: 1.3, power: 0.6 },
  device: { x: 0.24, y: 0.45, size: 1, power: 0.7 },
  audio: { x: 0.5, y: 0.5, size: 1.1, power: 0.55 },
  lighting: { x: 0.3, y: 0.4, size: 1.2, power: 0.8 },
  battery: { x: 0.16, y: 0.3, size: 1, power: 0.55 },
  profiles: { x: 0.12, y: 0.25, size: 0.9, power: 0.5 },
  drivers: { x: 0.85, y: 0.1, size: 1, power: 0.5 },
  diag: { x: 0.5, y: 0.85, size: 1.1, power: 0.55 },
  compat: { x: 0.8, y: 0.8, size: 1, power: 0.45 },
  settings: { x: 0.3, y: 0.05, size: 1, power: 0.45 },
};

export function arrive(node: HTMLElement, name: Name) {
  const all = (s: string) => [...node.querySelectorAll<HTMLElement>(s)];
  let undo: (() => void) | undefined;
  if (name !== "device") light(LAMP[name]);
  // O conteúdo das telas é montado antes desta ação; a de aparelho e a de início cuidam das próprias peças.
  if (motion.off) return;
  const h1 = node.querySelector<HTMLElement>("h1:not(.sr)");
  if (h1) undo = reveal(h1);
  const slim = all(".page > header > :not(h1)");
  if (slim.length) rise(slim, { y: 0, x: 14, delay: 0.06 });
  switch (name) {
    case "audio":
      rise(all(".studio"), { y: -14 });
      break;
    case "profiles":
      rise(all(".list"), { x: -22, y: 0 });
      rise(all(".cols .card"), { y: 18, delay: 0.08 });
      break;
    case "drivers":
      rise(all(".scroll > *"), { x: 18, y: 0 });
      break;
    case "battery": case "lighting":
      rise(all(".scroll > *"), { y: 26, scale: 0.985, d: 0.46 });
      break;
    case "settings": case "compat": case "diag":
      rise(all(".card"), { y: 16 });
      break;
  }
  return { destroy: () => undo?.() };
}

/** Saída curta. A tela que sai fica inerte na hora: nada do que está nela recebe clique. */
export function leave(node: HTMLElement) {
  node.inert = true;
  const d = motion.d(D.micro);
  if (d) gsap.to(node, { opacity: 0, scale: 0.988, duration: d, ease: "leave" });
  return { duration: d * 1000 };
}
