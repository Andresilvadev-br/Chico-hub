<script lang="ts" module>
  import { Draggable } from "gsap/Draggable";
  import { InertiaPlugin } from "gsap/InertiaPlugin";
  import { gsap } from "../lib/motion.svelte.ts";
  // Uma vez só: cada registro do Draggable soma ouvintes na janela.
  gsap.registerPlugin(Draggable, InertiaPlugin);
</script>

<script lang="ts">
  import { lightOn } from "../lib/ambient.ts";
  import { t } from "../lib/i18n.svelte.ts";
  import { D, draw, motion } from "../lib/motion.svelte.ts";
  import { modelOf } from "../lib/models.ts";
  import { photosOf, toneOf } from "../lib/photo.ts";
  import type { Relit } from "../lib/relight.ts";
  import type { Device, Group } from "../lib/types.ts";
  import DeviceArt from "./DeviceArt.svelte";
  import Icon, { type IconName } from "./Icon.svelte";
  import Model3D from "./Model3D.svelte";

  /** Palco do aparelho: aproximação, arraste com inércia, luz que segue o cursor e linhas até cada grupo de ajustes. */
  let { device, active, onpick, isPhoto = $bindable(false), solid = $bindable(false) }: { device: Device; active?: Group; onpick: (g: Group) => void; isPhoto?: boolean; solid?: boolean } = $props();
  const TAG: Partial<Record<Group, [IconName, string]>> = {
    sensor: ["sensor", "Sensor"], buttons: ["buttons", "Botões"], power: ["power", "Energia"], memory: ["memory", "Memória"],
    microphone: ["microphone", "Microfone"], lighting: ["lighting", "Iluminação"], screen: ["screen", "Tela"], audio: ["speaker", "Áudio"],
  };
  const groups = $derived(device.groups.filter((g) => TAG[g]).slice(0, 5));

  const model = $derived(modelOf(device));
  /** Sem foto oficial, o modelo 3D é a imagem do aparelho. */
  const start = $derived(`${device.id} ${!!model && !photosOf(device).length}`);
  $effect(() => { solid = start.endsWith("true"); });
  function turn(on: boolean) { if (on && zoom !== 1) scale(1); calm(); solid = on; }

  let box: HTMLElement;
  let pan: HTMLElement;
  let canvas: HTMLCanvasElement;
  let zoom = $state(1);
  let failed = $state(false);
  let wide = $state(0);
  type Rect = { x: number; y: number; w: number; h: number };
  let img = $state<Rect | null>(null);
  let size = $state({ w: 0, h: 0 });
  /** Contorno direito e inferior da peça em 48 fatias, lido da própria imagem. */
  let edge = $state<{ right: number[]; bottom: number[] } | null>(null);

  function contour(i: HTMLImageElement) {
    const N = 48, c = document.createElement("canvas");
    c.width = c.height = N;
    const g = c.getContext("2d", { willReadFrequently: true })!;
    g.drawImage(i, 0, 0, N, N);
    const p = g.getImageData(0, 0, N, N).data;
    const right = Array.from({ length: N }, () => 0), bottom = Array.from({ length: N }, () => 0);
    for (let y = 0; y < N; y++) for (let x = 0; x < N; x++) if (p[(y * N + x) * 4 + 3]! > 120) { right[y] = Math.max(right[y]!, (x + 1) / N); bottom[x] = Math.max(bottom[x]!, (y + 1) / N); }
    return { right, bottom };
  }
  let lit: Relit | null = null;
  let litFor = "";
  const pic = () => pan.querySelector<HTMLImageElement>("img");
  function measure() {
    const i = pic();
    if (!i?.naturalWidth || !box) return;
    const r = { w: pan.offsetWidth, h: pan.offsetHeight };
    const b = box.getBoundingClientRect();
    size = { w: b.width, h: b.height };
    const k = i.naturalWidth / i.naturalHeight;
    const w = Math.min(r.w, r.h * k), h = w / k;
    img = { x: pan.offsetLeft + (r.w - w) / 2, y: pan.offsetTop + (r.h - h) / 2, w, h };
    edge ??= contour(i);
    lit?.size(w * devicePixelRatio * zoom, h * devicePixelRatio * zoom);
  }
  function watch(el: HTMLElement) {
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    // A foto pode chegar depois, ou ser trocada pela versão maior ou por outra cor.
    const load = () => { edge = null; measure(); dim(); };
    el.addEventListener("load", load, true);
    return { destroy() { ro.disconnect(); el.removeEventListener("load", load, true); dim(); drag?.[0]?.kill(); } };
  }
  function dim() { lit?.dispose(); lit = null; litFor = ""; if (canvas) gsap.set(canvas, { opacity: 0 }); }

  let asking = false;
  async function glow(e: PointerEvent) {
    const i = pic();
    if (solid || !i?.naturalWidth || !img || motion.off || !motion.at("high") || e.pointerType === "touch" || device.kind === "monitor") return;
    const b = box.getBoundingClientRect();
    const nx = (e.clientX - b.left) / b.width, ny = (e.clientY - b.top) / b.height;
    if (!lit) {
      if (asking) return;
      asking = true;
      try {
        const { relight } = await import("../lib/relight.ts");
        if (!canvas?.isConnected) return;
        // Um canvas encerrado não aceita outro contexto: cada foto recebe o seu.
        const c = canvas.cloneNode() as HTMLCanvasElement;
        canvas.replaceWith(c);
        canvas = c;
        lit = relight(canvas, i);
        litFor = i.src;
        measure();
      } catch { /* sem WebGL a foto continua como está */ } finally { asking = false; }
    }
    if (!lit || litFor !== pic()?.src) return;
    gsap.to(canvas, { opacity: 1, duration: D.micro });
    lit.move(nx, ny);
  }
  const calm = () => lit?.rest(() => { if (canvas) gsap.set(canvas, { opacity: 0 }); });

  let drag: Draggable[] | undefined;
  function scale(z: number) {
    zoom = Math.min(3, Math.max(1, z));
    gsap.to(pan, { scale: zoom, ...(zoom === 1 ? { x: 0, y: 0 } : {}), duration: motion.d(D.open), onComplete: measure });
    drag ??= Draggable.create(pan, { type: "x,y", inertia: true, bounds: { minX: 0, maxX: 0, minY: 0, maxY: 0 }, edgeResistance: 0.8, cursor: "grab", activeCursor: "grabbing", zIndexBoost: false });
    const mx = (pan.offsetWidth * (zoom - 1)) / 2, my = (pan.offsetHeight * (zoom - 1)) / 2;
    drag[0]!.applyBounds({ minX: -mx, maxX: mx, minY: -my, maxY: my });
    if (zoom === 1) drag[0]!.disable(); else drag[0]!.enable();
  }
  function wheel(e: WheelEvent) { e.preventDefault(); if (solid) return; scale(zoom * (e.deltaY < 0 ? 1.18 : 0.85)); }

  /* Linhas: saem do contorno da peça. Indicam o aparelho, não a posição exata de um componente interno. */
  const upright = $derived(!!img && img.w / img.h < 0.95 && size.w - (img.x + img.w) > 60);
  const tags = $derived.by(() => {
    if (!img || !edge || zoom !== 1 || solid) return [];
    const n = groups.length, m = img, e = edge;
    return groups.map((g, i) => {
      const f = n === 1 ? 0.36 : 0.16 + (i * 0.6) / (n - 1);
      if (upright) {
        const y = m.y + m.h * f, x = m.x + m.w * (e.right[Math.floor(f * 48)] || 1);
        const tx = size.w - 46;
        return { g, tx, ty: y, d: `M${x - 5} ${y}H${tx}`, x: x - 5, y };
      }
      const k = (i + 1) / (n + 1), x = m.x + m.w * k, y = m.y + m.h * (e.bottom[Math.floor(k * 48)] || 1);
      const ty = Math.min(size.h - 24, m.y + m.h + 42);
      return { g, tx: x, ty, d: `M${x} ${y - 5}V${ty}`, x, y: y - 5 };
    });
  });
  let drawn = false;
  function lines(el: SVGSVGElement) {
    $effect(() => {
      if (!tags.length) { drawn = false; return; }
      if (drawn) return;
      drawn = true;
      draw(el.querySelectorAll("path"), { d: 0.5, delay: 0.42, each: 0.07 });
      gsap.fromTo(el.querySelectorAll("circle"), { scale: 0, transformOrigin: "50% 50%" }, { scale: 1, duration: motion.d(0.3), delay: motion.d(0.4), stagger: 0.07, ease: "pop" });
    });
  }
  const chip = (el: HTMLElement) => { gsap.fromTo(el, { opacity: 0, scale: 0.7 }, { opacity: 1, scale: 1, duration: motion.d(0.3), delay: motion.d(0.72), ease: "pop", clearProps: "opacity,transform" }); };
  $effect(() => { if (img && box) lightOn(box, toneOf(device), 0.8); });
</script>

<div class="stage" bind:this={box} bind:clientWidth={wide} use:watch onpointermove={glow} onpointerleave={calm} onwheel={wheel} role="presentation">
  <span class="floor" class:off={solid} style:left={img ? `${img.x - img.w * 0.05}px` : "0"} style:width={img ? `${img.w * 1.1}px` : "0"} style:top={img ? `${img.y + img.h - 14}px` : "0"}></span>
  <div class="pic" class:off={solid} data-art={device.id} bind:this={pan}>
    <DeviceArt kind={device.kind} finish={device.finish} layout={device.layout} vendor={device.vendor} model={device.model} large bind:isPhoto />
    <canvas bind:this={canvas} style:left={img ? `${img.x - pan.offsetLeft}px` : "0"} style:top={img ? `${img.y - pan.offsetTop}px` : "0"} style:width={`${img?.w ?? 0}px`} style:height={`${img?.h ?? 0}px`}></canvas>
  </div>
  <svg class="lines" width={size.w} height={size.h} aria-hidden="true" use:lines>
    {#each tags as l (l.g)}<path class:on={active === l.g} d={l.d} /><circle class:on={active === l.g} cx={l.x} cy={l.y} r="3.5" />{/each}
  </svg>
  {#each tags as l (l.g)}
    <button class="btn icon tag" class:on={active === l.g} use:chip style:left={`${l.tx - 19}px`} style:top={`${l.ty - 19}px`} title={t(TAG[l.g]![1])} aria-label={t("Ir para {g}", { g: t(TAG[l.g]![1]) })} onclick={() => onpick(l.g)}><Icon name={TAG[l.g]![0]} size={18} /></button>
  {/each}
  {#if solid && model}<Model3D {device} {model} small={wide < 330} {onpick} onfail={() => { failed = true; solid = false; }} />{/if}
  <div class="zoom">
    {#if model && !failed}<button class="btn" aria-pressed={solid} onclick={() => turn(!solid)}>{solid ? t(photosOf(device).length ? "Ver a foto" : "Ver ilustração") : t("Girar em 3D")}</button>{/if}
    {#if !solid}
      {#if zoom > 1}<button class="btn icon" aria-label={t("Afastar")} title={t("Afastar")} onclick={() => scale(zoom / 1.5)}><Icon name="minimize" size={18} /></button>{/if}
      <button class="btn icon" aria-label={t("Aproximar")} title={t("Aproximar")} disabled={zoom >= 3} onclick={() => scale(zoom * 1.5)}><Icon name="plus" size={18} /></button>
    {/if}
  </div>
</div>

<style>
  .stage { position: relative; min-height: 0; min-width: 0; overflow: hidden; border-radius: var(--r); }
  .pic { position: absolute; inset: 8px 12px 26px; }
  canvas { position: absolute; opacity: 0; pointer-events: none; }
  .floor { position: absolute; height: 34px; border-radius: 50%; background: radial-gradient(closest-side, rgb(0 0 0 / 0.62), transparent); pointer-events: none; }
  .off { visibility: hidden; }
  .lines { position: absolute; inset: 0; pointer-events: none; overflow: visible; }
  path { fill: none; stroke: color-mix(in srgb, var(--text) 34%, transparent); stroke-width: 1; }
  circle { fill: var(--text); }
  path.on { stroke: var(--accent-text); stroke-width: 1.5; }
  circle.on { fill: var(--accent-text); }
  .tag { position: absolute; border-radius: 50%; }
  .tag.on { background: var(--accent); color: var(--on-accent); }
  .zoom { position: absolute; left: 0; bottom: 0; display: flex; gap: 6px; }
</style>
