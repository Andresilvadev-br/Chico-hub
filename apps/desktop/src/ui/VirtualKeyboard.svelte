<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { type Cap, caps } from "../lib/keys.ts";
  import type { Board, Paint } from "../lib/keys3d.ts";
  import { gsap, motion, pill } from "../lib/motion.svelte.ts";
  import { app, text } from "../lib/state.svelte.ts";
  import type { Device, DiagEvent } from "../lib/types.ts";

  /** `light`: cor, brilho (0–1) e velocidade (0–1) escolhidos agora, para a prévia. Sem ele, só o teste de teclas. */
  let { device, light }: { device: Device; light?: { color: string; brightness: number; speed: number } } = $props();
  type Mode = "solid" | "breath" | "wave" | "rainbow" | "touch";
  const MODES: [Mode, string][] = [["solid", "Fixa"], ["breath", "Respiração"], ["wave", "Onda"], ["rainbow", "Arco-íris"], ["touch", "Ao toque"]];
  let mode = $state<Mode>("solid");
  let testing = $state(false);
  let seen = $state(0);
  let last = $state("");
  let error = $state("");
  let canvas = $state<HTMLCanvasElement>();
  let made: Board | null = null;
  let flat = $state(false);
  let down = $state<Record<number, boolean>>({});
  const layout = $derived(device.layout ?? "full");
  const grid = $derived(caps(layout));

  const hits: { x: number; y: number; at: number }[] = [];
  const hit = new Set<number>();
  function tap(k: { x: number; y: number; w: number; scan: number; label: string }) {
    hits.push({ x: k.x + k.w / 2, y: k.y, at: gsap.ticker.time });
    if (hits.length > 12) hits.shift();
    last = k.label || t("Espaço");
    if (mode === "touch") paint();
  }
  const paint = () => {
    if (!made) return;
    const l = light, m = l ? mode : "solid", v = 0.25 + (l?.speed ?? 0.4) * 2.2;
    const f: Paint = (k, _i, time, c) => {
      if (!l) { c.setRGB(0.5, 0.55, 0.64); }
      else if (m === "rainbow") c.setHSL((((k.x + k.y * 0.4) / 18 - time * v * 0.12) % 1 + 1) % 1, 1, 0.5).multiplyScalar(l.brightness);
      else {
        c.set(l.color);
        let a = 1;
        if (m === "breath") a = 0.5 - 0.5 * Math.cos(time * v * 1.6);
        else if (m === "wave") a = 0.12 + 0.88 * (0.5 + 0.5 * Math.sin(k.x * 0.55 + k.y * 0.25 - time * v * 2.4)) ** 2;
        else if (m === "touch") {
          a = 0.05;
          for (const h of hits) {
            const age = gsap.ticker.time - h.at, d = Math.hypot(k.x + k.w / 2 - h.x, k.y - h.y);
            a = Math.max(a, Math.max(0, 1 - Math.abs(d - age * v * 5) / 1.3) * Math.max(0, 1 - age * 0.9));
          }
        }
        c.multiplyScalar(a * l.brightness);
      }
      if (testing && hit.has(k.scan)) c.setRGB(0.12, 0.72, 0.36);
    };
    made.paint(f, !!l && m !== "solid" && visible);
  };
  let visible = $state(true);
  $effect(() => { void light?.color; void light?.brightness; void light?.speed; void mode; void testing; void visible; void app.settings.theme; paint(); });

  $effect(() => {
    if (!canvas) return;
    const el = canvas, l = layout, dark = app.settings.theme === "dark";
    let live = true, ro: ResizeObserver | undefined;
    const io = new IntersectionObserver((e) => (visible = e.at(-1)!.isIntersecting));
    io.observe(el);
    void Promise.all([import("../lib/keys3d.ts"), document.fonts.load('620 32px "Archivo Variable"')]).then(([{ board }]) => {
      if (!live) return;
      made = board(el, l, dark, (k: Cap | null, on) => { if (k && on) tap(k); });
      ro = new ResizeObserver(() => made?.size());
      ro.observe(el);
      paint();
      gsap.fromTo(el, { opacity: 0 }, { opacity: 1, duration: motion.d(0.4) });
    }).catch(() => (flat = true));
    return () => { live = false; ro?.disconnect(); io.disconnect(); made?.dispose(); made = null; };
  });

  function take(e: DiagEvent) {
    if (e.type !== "key") return;
    if (e.down) {
      const k = grid.list.find((x) => x.scan === e.scan);
      if (k && !hit.has(e.scan)) { hit.add(e.scan); seen = hit.size; }
      if (k) tap(k);
    }
    down[e.scan] = e.down;
    made?.press(e.scan, e.down);
    paint();
  }
  const block = (e: KeyboardEvent) => { if (testing && !e.ctrlKey && e.key !== "Escape") e.preventDefault(); };
  let off: (() => void) | undefined;
  async function test(on: boolean) {
    testing = on;
    off?.();
    off = undefined;
    hit.clear();
    seen = 0;
    down = {};
    try {
      if (on) off = app.api.on("diag", take);
      await app.api.call("diag.input", { on });
      error = "";
    } catch (e) { error = t(text(e)); testing = false; off?.(); }
  }
  onMount(() => () => { if (testing) void test(false); });
</script>

<svelte:window onkeydowncapture={block} />
<div class="vk">
  {#if motion.level === "eco" || flat}
    <div class="flat" style:--w={grid.w} style:--h={grid.h} style:--k={light?.color ?? "#8c97aa"} style:--b={light?.brightness ?? 0.5}>
      {#each grid.list as k (`${k.scan}-${k.x}`)}<span class:long={k.label.length > 2} class:down={down[k.scan]} style:left={`${(k.x / grid.w) * 100}%`} style:top={`${(k.y / grid.h) * 100}%`} style:width={`calc(${(k.w / grid.w) * 100}% - 3px)`} style:height={`calc(${100 / grid.h}% - 3px)`}>{k.label}</span>{/each}
    </div>
  {:else}
    {#key `${layout}-${app.settings.theme}`}<canvas bind:this={canvas} style:aspect-ratio={`${grid.w + 1} / ${(grid.h + 1.1) * 0.96}`} role="img" aria-label={t("Teclado virtual")}></canvas>{/key}
  {/if}
  <div class="bar">
    {#if light}
      <div class="seg" role="radiogroup" aria-label={t("Efeito da prévia")} use:pill={() => mode}>{#each MODES as [k, l] (k)}<button role="radio" aria-checked={mode === k} onclick={() => (mode = k)}>{t(l)}</button>{/each}</div>
    {/if}
    <button class="btn" aria-pressed={testing} class:primary={testing} onclick={() => test(!testing)}>{t(testing ? "Parar teste" : "Testar teclas")}</button>
  </div>
  <p class="dim note">
    {#if error}<span class="bad">{error}</span>{:else if testing}{t("{n} teclas responderam. Última: {k}. Nada do que você digita é guardado.", { n: seen, k: last || "–" })}
    {:else if light}{t("Prévia na tela. Cor, brilho e velocidade só mudam no teclado depois de Aplicar; o efeito é o que está gravado nele.")}
    {:else}{t("Desenho no padrão ABNT2. Aperte as teclas durante o teste para ver cada uma responder.")}{/if}
  </p>
</div>

<style>
  .vk { container: vk / inline-size; display: grid; gap: 14px; min-width: 0; }
  canvas { display: block; width: 100%; max-height: 46vh; touch-action: none; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  .bar .seg { flex: 0 1 auto; }
  .note { font-size: 14px; max-width: 80ch; }
  .flat { position: relative; aspect-ratio: calc(var(--w) / var(--h)); max-width: 1100px; font-size: clamp(6px, 1.7cqw, 13px); }
  .flat span { position: absolute; display: grid; place-items: center; overflow: hidden; border-radius: 6px; background: var(--raised); box-shadow: var(--metal), inset 0 -2px 0 color-mix(in srgb, var(--k) calc(var(--b) * 100%), transparent); font-weight: 560; }
  /* Largura de uma tecla dividida pela maior legenda. */
  .flat .long { font-size: min(13px, calc((5.3cqw - 3px) / 3.2)); }
  @container vk (max-width: 460px) { .flat .long { font-size: 0; } }
  .flat .down { background: var(--accent); color: var(--on-accent); }
</style>
