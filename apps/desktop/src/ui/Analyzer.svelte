<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { D, gsap, loop, motion } from "../lib/motion.svelte.ts";
  import { app } from "../lib/state.svelte.ts";
  import type { Spectrum } from "../lib/types.ts";

  /** Espectro e picos do som que está saindo agora, medidos em Rust por WASAPI. Sem som, o desenho para. */
  let { output }: { output: string } = $props();
  let canvas: HTMLCanvasElement;
  let clip = $state(false);
  let peak = $state<[string, string]>(["–", "–"]);
  const N = 56, LOW = 30, HIGH = 18_000, FLOOR = -78;
  const at = (hz: number) => Math.log(hz / LOW) / Math.log(HIGH / LOW);

  let goal: number[] = Array.from({ length: N }, () => 0), now = [...goal], hold = [...goal];
  let vu = [0, 0], vuGoal = [0, 0], vuHold = [0, 0];
  let stop: (() => void) | null = null;
  let last = 0;
  const db = (v: number) => (v > 0 ? 20 * Math.log10(v) : -Infinity);
  const unit = (v: number) => Math.max(0, 1 - Math.max(-60, db(v)) / -60);

  function take(s: Spectrum) {
    goal = s.bands;
    vuGoal = s.peak.map(unit);
    const say = (v: number) => (v > 0.001 ? `${db(v).toFixed(1)}` : "–");
    if (gsap.ticker.time - last > 0.2) { last = gsap.ticker.time; peak = [say(s.peak[0]), say(s.peak[1])]; }
    if (s.peak[0] >= 0.999 || s.peak[1] >= 0.999) clip = true;
    stop ??= loop(frame);
  }
  let w = 0, h = 0, g: CanvasRenderingContext2D;
  let ink = { accent: "#2f6bff", line: "#222", dim: "#999", warn: "#fa0", bad: "#f55" };
  $effect(() => {
    void app.settings.theme; void app.settings.accent;
    const s = getComputedStyle(document.documentElement), v = (n: string) => s.getPropertyValue(n).trim();
    ink = { accent: v("--accent"), line: v("--line"), dim: v("--dim"), warn: v("--warn"), bad: v("--bad") };
    paint();
  });

  let before = 0;
  function frame(time: number) {
    const dt = Math.min(0.05, time - before || 0.016);
    before = time;
    // Sobe em ~25 ms e desce devagar: lê como um medidor de estúdio, não como ruído.
    const up = 1 - Math.exp(-dt / 0.025), dn = 1 - Math.exp(-dt / 0.16);
    let moving = false;
    const step = (a: number, b: number) => { const v = a + (b - a) * (b > a ? up : dn); if (Math.abs(v - b) > 0.002) moving = true; return v; };
    now = now.map((v, i) => step(v, goal[i] ?? 0));
    hold = hold.map((v, i) => { const x = Math.max(now[i]!, v - dt * 0.28); if (x > now[i]! + 0.002) moving = true; return x; });
    vu = vu.map((v, i) => step(v, vuGoal[i]!));
    vuHold = vuHold.map((v, i) => { const x = Math.max(vu[i]!, v - dt * 0.35); if (x > vu[i]! + 0.002) moving = true; return x; });
    paint();
    if (!moving) { stop = null; return false; }
  }
  function paint() {
    if (!g || !w) return;
    const k = devicePixelRatio, meter = 92, W = w - meter - 26, H = h - 20;
    g.setTransform(k, 0, 0, k, 0, 0);
    g.clearRect(0, 0, w, h);
    g.font = '500 11px "Archivo Variable", sans-serif';
    g.fillStyle = ink.dim;
    g.strokeStyle = ink.line;
    g.lineWidth = 1;
    g.textAlign = "left";
    for (const d of [-18, -36, -54]) {
      const y = Math.round((d / FLOOR) * H) + 0.5;
      g.beginPath(); g.moveTo(0, y); g.lineTo(W, y); g.stroke();
    }
    g.textAlign = "center";
    for (const [f, l] of [[60, "60"], [250, "250"], [1000, "1k"], [4000, "4k"], [12000, "12k"]] as const) g.fillText(l, at(f) * W, h - 4);
    // Curva suave por pontos médios, com a área embaixo.
    const x = (i: number) => ((i + 0.5) / N) * W, y = (v: number) => H - v * H;
    const curve = (a: number[]) => {
      g.beginPath();
      g.moveTo(0, y(a[0]!));
      for (let i = 0; i < N - 1; i++) g.quadraticCurveTo(x(i), y(a[i]!), (x(i) + x(i + 1)) / 2, (y(a[i]!) + y(a[i + 1]!)) / 2);
      g.lineTo(W, y(a[N - 1]!));
    };
    const fill = g.createLinearGradient(0, 0, 0, H);
    fill.addColorStop(0, `${ink.accent}cc`);
    fill.addColorStop(1, `${ink.accent}0a`);
    curve(now); g.lineTo(W, H); g.lineTo(0, H); g.closePath(); g.fillStyle = fill; g.fill();
    curve(now); g.strokeStyle = ink.accent; g.lineWidth = 2; g.stroke();
    if (motion.at("balanced")) { curve(hold); g.globalAlpha = 0.4; g.lineWidth = 1; g.strokeStyle = ink.dim; g.stroke(); g.globalAlpha = 1; }
    g.fillStyle = ink.dim;
    g.textAlign = "right";
    for (const d of [-18, -36, -54]) g.fillText(`${d}`, W - 3, (d / FLOOR) * H - 5);
    // Canais: 0 dBFS no topo, −60 embaixo.
    const x0 = W + 30;
    g.textAlign = "center";
    for (let c = 0; c < 2; c++) {
      const bx = x0 + c * 46, cells = Math.floor(H / 5);
      for (let i = 0; i < cells; i++) {
        const v = (i + 0.5) / cells, on = v <= vu[c]!;
        g.fillStyle = on ? (v > 0.95 ? ink.bad : v > 0.8 ? ink.warn : ink.accent) : ink.line;
        g.fillRect(bx, H - (i + 1) * 5 + 1.5, 30, 3.5);
      }
      if (vuHold[c]! > 0.01) { g.fillStyle = ink.dim; g.fillRect(bx, Math.max(0, H - vuHold[c]! * cells * 5 - 1), 30, 2); }
      g.fillStyle = ink.dim;
      g.fillText(c ? "R" : "L", bx + 15, h - 4);
    }
  }
  onMount(() => {
    g = canvas.getContext("2d")!;
    const ro = new ResizeObserver(() => {
      w = canvas.clientWidth; h = canvas.clientHeight;
      canvas.width = Math.round(w * devicePixelRatio); canvas.height = Math.round(h * devicePixelRatio);
      paint();
    });
    ro.observe(canvas);
    const off = app.api.on("audio-spectrum", take);
    return () => { off(); stop?.(); ro.disconnect(); };
  });
  const lamp = (el: HTMLElement) => { gsap.fromTo(el, { scale: 0.6, opacity: 0 }, { scale: 1, opacity: 1, duration: motion.d(D.micro), ease: "pop" }); };
</script>

<div class="studio">
  <div class="head"><h2>{output || t("Nenhuma saída de áudio ativa.")}</h2>
    {#if clip}<button class="clip" use:lamp title={t("O som chegou a 0 dBFS e pode ter distorcido. Clique para apagar.")} onclick={() => (clip = false)}>{t("Clipe")}</button>{/if}
    <span class="num dim">{t("Pico {l} / {r} dBFS", { l: peak[0], r: peak[1] })}</span></div>
  <canvas bind:this={canvas} role="img" aria-label={t("Espectro do som na saída padrão")}></canvas>
</div>

<style>
  .studio { padding: 14px 20px 10px; border-radius: var(--r); background: var(--surface); box-shadow: var(--metal); }
  .head { display: flex; align-items: center; gap: 14px; margin-bottom: 8px; min-height: 26px; }
  h2 { flex: 1; min-width: 0; font-size: 16px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .head .num { font-size: 13px; white-space: nowrap; }
  canvas { display: block; width: 100%; height: clamp(96px, 17vh, 210px); }
  .clip { flex: none; padding: 3px 11px; border-radius: 7px; background: var(--bad); color: #190503; font-size: 13px; font-weight: 680; }
</style>
