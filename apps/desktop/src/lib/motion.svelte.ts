/**
 * Sistema central de movimento. Uma única volta de quadro (o ticker do GSAP) serve a todas as engines.
 *
 * Quem controla o quê, para duas engines nunca disputarem a mesma propriedade:
 * - GSAP: transform e opacity de telas, peças e SVG, e tudo o que tem linha do tempo.
 * - Ultra Motion X: molas que seguem o ponteiro (camadas `.float`), partículas da abertura e o governador de qualidade.
 * - CSS: cores, bordas e a propriedade individual `scale` ao pressionar.
 * - Three.js: só o que está dentro dos próprios canvas.
 */
import { animate, configureEngine, type Engine, FidelityController, getEngine, RefreshEstimator } from "@ultra-motion-x/web";
import { gsap } from "gsap";
import { CustomEase } from "gsap/CustomEase";
import { CustomWiggle } from "gsap/CustomWiggle";
import { DrawSVGPlugin } from "gsap/DrawSVGPlugin";
import { Flip } from "gsap/Flip";
import { MorphSVGPlugin } from "gsap/MorphSVGPlugin";
import { MotionPathPlugin } from "gsap/MotionPathPlugin";
import { SplitText } from "gsap/SplitText";

gsap.registerPlugin(CustomEase, CustomWiggle, DrawSVGPlugin, Flip, MorphSVGPlugin, MotionPathPlugin, SplitText);
export { Flip, gsap, SplitText };

/** Duração em segundos, dentro das faixas do projeto. */
export const D = { press: 0.09, hover: 0.14, micro: 0.2, open: 0.28, page: 0.38, product: 0.62 } as const;
CustomEase.create("out", "M0,0 C0.16,1 0.3,1 1,1");
CustomEase.create("move", "M0,0 C0.62,0.02 0.1,1 1,1");
CustomEase.create("pop", "M0,0 C0.2,0.9 0.3,1.18 1,1");
CustomEase.create("leave", "M0,0 C0.4,0 1,1 1,1");
CustomWiggle.create("nope", { wiggles: 5, type: "easeOut" });
gsap.defaults({ ease: "out", duration: D.open, overwrite: "auto" });
gsap.config({ nullTargetWarn: false });

export type Quality = "auto" | "eco" | "balanced" | "high" | "ultra";
const LEVELS = ["eco", "balanced", "high", "ultra"] as const;

class Motion {
  /** Nível em vigor; em automático muda com a medição real dos quadros. */
  level = $state<(typeof LEVELS)[number]>("high");
  hz = $state(0);
  /** Intensidade escolhida, 0 a 1,5. Zero desliga os deslocamentos. */
  amount = $state(1);
  /** Janela minimizada ou escondida: nada é desenhado. */
  asleep = $state(false);
  #reduce = $state(false);
  #setting: Quality = "auto";
  #gov = new FidelityController({ min: 0, max: 3, initial: 2 as const, upgradeAfter: 360, cooldown: 90 });
  #refresh = new RefreshEstimator();
  frames = { drawn: 0, late: 0 };

  constructor() {
    gsap.matchMedia().add("(prefers-reduced-motion: reduce)", () => {
      this.#reduce = true;
      return () => (this.#reduce = false);
    });
    if (software()) this.#gov = new FidelityController({ min: 0, max: 0, initial: 0 });
    document.addEventListener("visibilitychange", () => this.sleep(document.hidden));
  }
  get off() { return this.#reduce || this.amount === 0; }
  at(l: (typeof LEVELS)[number]) { return LEVELS.indexOf(this.level) >= LEVELS.indexOf(l); }
  /** Duração ajustada: movimento desligado termina no mesmo quadro. */
  d(s: number) { return this.off ? 0 : s; }
  /** Distância ajustada pela intensidade. */
  px(n: number) { return this.off ? 0 : n * Math.min(1.2, this.amount); }

  configure(q: Quality, amount: number) {
    this.amount = amount;
    this.#setting = q;
    configured().a11y.set({ reducedMotion: amount === 0 ? "always" : "user", maxIntensity: Math.min(1, amount) });
    this.#apply();
  }
  #apply() {
    this.level = this.#setting === "auto" ? LEVELS[Math.min(3, this.#gov.level)]! : this.#setting;
    const root = document.documentElement;
    root.dataset.quality = this.level;
    root.classList.toggle("still", this.off);
  }
  sleep(on: boolean) {
    if (this.asleep === on) return;
    this.asleep = on;
    document.documentElement.classList.toggle("asleep", on);
    if (on) gsap.ticker.sleep();
    else {
      this.#refresh.breakContinuity();
      gsap.ticker.wake();
    }
  }

  /* Só mede enquanto há algo em movimento: medir sozinho manteria a tela acordada. */
  #busy = 0;
  #last = 0;
  #measure = () => {
    const now = performance.now();
    const gap = now - this.#last;
    this.#last = now;
    if (gap > 250) return this.#refresh.breakContinuity();
    this.#refresh.sample(now);
    if (!this.#refresh.hasEstimate) return;
    this.hz = this.#refresh.hz;
    const late = gap > this.#refresh.intervalMs * 1.6;
    this.frames.drawn++;
    if (late) this.frames.late++;
    if (this.#gov.observe(late) && this.#setting === "auto") this.#apply();
  };
  busy(on: boolean) {
    this.#busy += on ? 1 : -1;
    if (on && this.#busy === 1) {
      this.#last = performance.now();
      gsap.ticker.add(this.#measure);
    } else if (!this.#busy) {
      gsap.ticker.remove(this.#measure);
      this.#refresh.breakContinuity();
    }
  }
}

/** Sem placa de vídeo, desenhar luz e profundidade custa CPU: fica no nível econômico. */
function software() {
  const gl = document.createElement("canvas").getContext("webgl");
  const info = gl?.getExtension("WEBGL_debug_renderer_info");
  const name = info ? String(gl!.getParameter(info.UNMASKED_RENDERER_WEBGL)) : "";
  gl?.getExtension("WEBGL_lose_context")?.loseContext();
  return !gl || /swiftshader|basic render|llvmpipe/i.test(name);
}

/** A Ultra Motion X usa o mesmo quadro do GSAP em vez de abrir um segundo laço. */
let umx: Engine | undefined;
function configured(): Engine {
  if (umx) return umx;
  let wait: { id: number; cb: (t: number) => void }[] = [];
  let seq = 0;
  // Registrar de novo dentro do próprio quadro faria o ticker chamar `run` sem fim naquele quadro.
  let on = false;
  const run = () => {
    const now = wait;
    wait = [];
    for (const w of now) w.cb(performance.now());
    if (!wait.length) { on = false; gsap.ticker.remove(run); }
  };
  umx = configureEngine({
    powerAware: true,
    driver: {
      kind: "gsap", now: () => performance.now(),
      request(cb: (t: number) => void) {
        if (!on) { on = true; gsap.ticker.add(run); }
        wait.push({ id: ++seq, cb });
        return seq;
      },
      cancel(h: number) { wait = wait.filter((w) => w.id !== h); },
    } as never,
  });
  return umx;
}
export const engine = () => umx ?? getEngine();
export const motion = new Motion();

/* ---- Linhas do tempo com nome e prioridade ---- */
const live = new Map<string, { tl: gsap.core.Timeline; rank: number }>();
/**
 * Toca uma linha do tempo. Repetir a mesma chave substitui a anterior a partir de onde ela estava;
 * uma prioridade menor não interrompe uma maior.
 */
export function play(key: string, build: (tl: gsap.core.Timeline) => void, rank = 0, done?: () => void): gsap.core.Timeline | null {
  const old = live.get(key);
  if (old && old.rank > rank) return null;
  stop(key);
  const tl = gsap.timeline({ onComplete: () => { end(key, tl); done?.(); } });
  live.set(key, { tl, rank });
  motion.busy(true);
  build(tl);
  if (motion.off) tl.progress(1);
  return tl;
}
function end(key: string, tl: gsap.core.Timeline) {
  if (live.get(key)?.tl !== tl) return;
  live.delete(key);
  motion.busy(false);
}
export function stop(key: string) {
  const o = live.get(key);
  if (!o) return;
  o.tl.kill();
  end(key, o.tl);
}
export const running = () => live.size;

/** Função chamada a cada quadro até devolver `false` ou ser cancelada. */
export function loop(f: (t: number) => boolean | void): () => void {
  let on = true;
  const tick = (t: number) => { if (f(t) === false) off(); };
  const off = () => { if (on) { on = false; gsap.ticker.remove(tick); motion.busy(false); } };
  gsap.ticker.add(tick);
  motion.busy(true);
  return off;
}

/* ---- Movimentos reutilizados ---- */
let serial = 0;
type Targets = gsap.TweenTarget;
/** Entrada progressiva. Limpa os estilos no fim para o CSS voltar a mandar. */
export function rise(els: Targets, o: { y?: number; x?: number; scale?: number; delay?: number; each?: number; d?: number; key?: string } = {}) {
  const list = gsap.utils.toArray<HTMLElement>(els as never);
  if (!list.length) return;
  const each = Math.min(o.each ?? 0.035, 0.3 / list.length);
  play(o.key ?? `rise-${++serial}`, (tl) => tl.fromTo(list,
    { opacity: 0, x: motion.px(o.x ?? 0), y: motion.px(o.y ?? 14), scale: o.scale ?? 1 },
    { opacity: 1, x: 0, y: 0, scale: 1, duration: o.d ?? D.page, stagger: each, delay: o.delay ?? 0, clearProps: "opacity,transform,translate,rotate,scale" }));
}
/** Troca de número com interpolação, sempre terminando no valor exato. */
export function count(el: HTMLElement, get: () => { v: number; f: (n: number) => string }) {
  const at = { v: get().v };
  $effect(() => {
    const { v, f } = get();
    if (motion.off || motion.asleep) { at.v = v; el.textContent = f(v); return; }
    const tw = gsap.to(at, { v, duration: D.open, onUpdate: () => { el.textContent = f(at.v); }, onComplete: () => { el.textContent = f(v); } });
    el.textContent = f(at.v);
    return () => void tw.kill();
  });
}
/** Recusa ou falha: balança uma vez. */
export const shake = (el: HTMLElement) => play(`shake-${el.className}`, (tl) => tl.fromTo(el, { x: 0 }, { x: motion.px(7), duration: 0.42, ease: "nope", clearProps: "transform" }), 1);
/** Título revelado por palavras; desfaz a divisão no fim para leitores de tela e quebras de linha. */
export function reveal(el: HTMLElement, delay = 0) {
  if (motion.off) return;
  // A divisão trabalha numa cópia: os nós originais são os que o Svelte atualiza e voltam intactos.
  const own = [...el.childNodes];
  el.replaceChildren(...own.map((n) => n.cloneNode(true)));
  const s = SplitText.create(el, { type: "words", mask: "words", aria: "none" });
  let over = false;
  const undo = () => { if (over) return; over = true; s.revert(); el.replaceChildren(...own); };
  play(`reveal-${++serial}`, (tl) => tl.from(s.words, { yPercent: 105, duration: 0.5, stagger: 0.045, delay }), 0, undo);
  return undo;
}
/** Traço que se desenha. */
export const draw = (els: Targets, o: { d?: number; each?: number; delay?: number } = {}) =>
  play(`draw-${++serial}`, (tl) => tl.fromTo(els, { drawSVG: "0%" }, { drawSVG: "100%", duration: o.d ?? 0.55, stagger: o.each ?? 0.04, delay: o.delay ?? 0, ease: "move", clearProps: "strokeDasharray,strokeDashoffset" }));

/** Marca que desliza até o item ativo (menu, abas, seletores). */
export function pill(root: HTMLElement, get: () => unknown) {
  const mark = document.createElement("i");
  mark.className = "pill";
  mark.setAttribute("aria-hidden", "true");
  root.prepend(mark);
  let placed = false;
  const place = (soft: boolean) => {
    const on = root.querySelector<HTMLElement>("[aria-checked=true], [aria-current]:not([aria-current=false]), [aria-selected=true]");
    if (!on) { mark.style.opacity = "0"; placed = false; return; }
    const to = { x: on.offsetLeft, y: on.offsetTop, width: on.offsetWidth, height: on.offsetHeight, opacity: 1 };
    if (soft && placed && !motion.off) gsap.to(mark, { ...to, duration: D.open, ease: "out" });
    else { gsap.killTweensOf(mark); gsap.set(mark, to); }
    placed = true;
  };
  const ro = new ResizeObserver(() => { if (!gsap.isTweening(mark)) place(false); });
  ro.observe(root);
  $effect(() => { get(); place(true); });
  return { destroy() { ro.disconnect(); gsap.killTweensOf(mark); mark.remove(); } };
}

/** Profundidade que segue o cursor: a mola é da Ultra Motion X e a camada `.float` é só dela. */
export function follow(host: HTMLElement, o: { max?: number } = {}) {
  const float = host.querySelector<HTMLElement>(".float");
  const sheen = host.querySelector<HTMLElement>(".sheen");
  let box: DOMRect | null = null;
  const sx = sheen && gsap.quickTo(sheen, "x", { duration: 0.35, ease: "power3" });
  const sy = sheen && gsap.quickTo(sheen, "y", { duration: 0.35, ease: "power3" });
  // Prioridade comum de propósito: a decorativa é pausada em bateria e, sem terminar, manteria o laço acordado.
  const spring = { spring: "gentle" } as const;
  let run: { stop(): void } | null = null;
  const move = (e: PointerEvent) => {
    if (motion.off || !motion.at("balanced") || e.pointerType === "touch") return;
    box ??= host.getBoundingClientRect();
    const nx = (e.clientX - box.left) / box.width, ny = (e.clientY - box.top) / box.height;
    sx?.(nx * box.width);
    sy?.(ny * box.height);
    if (!float) return;
    const m = (o.max ?? 5) * motion.amount;
    run = animate(float, { rotateY: (nx - 0.5) * m * 2, rotateX: (0.5 - ny) * m * 1.4, x: (nx - 0.5) * m * 1.6, y: (ny - 0.5) * m * 1.2 - 4 }, spring as never);
  };
  const leave = () => {
    box = null;
    if (float && run) run = animate(float, { rotateX: 0, rotateY: 0, x: 0, y: 0 }, spring as never);
  };
  host.addEventListener("pointermove", move, { passive: true });
  host.addEventListener("pointerleave", leave);
  return { destroy() { host.removeEventListener("pointermove", move); host.removeEventListener("pointerleave", leave); run?.stop(); gsap.killTweensOf(sheen); } };
}

/** Abre empurrando o que vem abaixo; usar como `in:unfold`. */
export function unfold(el: HTMLElement) {
  const d = motion.d(D.open);
  gsap.fromTo(el, { height: 0, opacity: 0, overflow: "hidden" }, { height: "auto", opacity: 1, duration: d, clearProps: "height,opacity,overflow" });
  return { duration: d * 1000 };
}
/** Fecha e só então sai do documento; usar como `out:fold`. */
export function fold(el: HTMLElement) {
  const d = motion.d(D.micro);
  gsap.to(el, { height: 0, opacity: 0, paddingBlock: 0, marginBlock: 0, overflow: "hidden", duration: d, ease: "leave" });
  return { duration: d * 1000 };
}
/** Reordena a lista sem salto: cada peça desliza de onde estava. `order` diz quando a ordem mudou. */
export function shuffle(root: HTMLElement, o: { select: string; order: () => string }) {
  let state: Flip.FlipState | null = null;
  let last = "";
  $effect.pre(() => {
    const now = o.order();
    if (last && now !== last && !motion.off) state = Flip.getState(root.querySelectorAll(o.select));
    last = now;
  });
  $effect(() => {
    o.order();
    if (!state) return;
    const s = state;
    state = null;
    Flip.from(s, { targets: root.querySelectorAll(o.select), duration: D.page, ease: "move", clearProps: "transform", onEnter: (els) => gsap.fromTo(els, { opacity: 0 }, { opacity: 1, duration: D.open, clearProps: "opacity" }) });
  });
}
