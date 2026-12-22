<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { count, D, gsap, motion } from "../lib/motion.svelte.ts";
  import type { Control, DpiConfig } from "../lib/types.ts";
  import Icon from "./Icon.svelte";
  let { control, value = $bindable() }: { control: Extract<Control, { type: "dpi_stages" }>; value: DpiConfig } = $props();
  const { min, max, step, max_stages, min_stages } = $derived(control);
  let track: HTMLElement;
  const COLORS = ["#ff5a4f", "#2f6bff", "#46c98b", "#ffb14a", "#a07bff", "#f3f5f8", "#ff6fb0", "#3fd0e0"];
  // Escala logarítmica: a faixa útil (400–3200) ocupa a maior parte do trilho.
  const pos = (d: number) => (Math.log(d / min) / Math.log(max / min)) * 100;
  const snap = (d: number) => Math.min(max, Math.max(min, Math.round((d - min) / step) * step + min));
  const setX = (i: number, d: number) => {
    const s = value.stages[i]!;
    const old = s.x;
    s.x = snap(d);
    if (!control.xy) s.y = s.x;
    // Encaixe: passar por uma marca de centena acende a régua por um instante.
    if (old !== s.x && Math.floor(old / 100) !== Math.floor(s.x / 100)) click(s.x);
  };
  let flash = $state<HTMLElement>();
  function click(d: number) {
    if (flash) gsap.fromTo(flash, { left: `${pos(d)}%`, opacity: 0.95, scaleY: 1 }, { left: `${pos(d)}%`, opacity: 0, scaleY: 0.5, duration: motion.d(D.open) });
  }
  let held = $state(-1);
  function grab(e: PointerEvent, i: number) {
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    value.active = i;
    held = i;
    const r = track.getBoundingClientRect();
    const move = (ev: PointerEvent) => {
      const raw = min * (max / min) ** Math.min(1, Math.max(0, (ev.clientX - r.left) / r.width));
      // Shift afina o ajuste ao passo do sensor.
      setX(i, ev.shiftKey ? raw : raw >= 1000 ? Math.round(raw / 100) * 100 : Math.round(raw / 10) * 10);
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("lostpointercapture", () => { held = -1; el.removeEventListener("pointermove", move); }, { once: true });
  }
  function key(e: KeyboardEvent, i: number) {
    const d = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 10, PageDown: -10 }[e.key];
    if (!d) return;
    e.preventDefault();
    setX(i, value.stages[i]!.x + d * Math.max(step, 10));
  }
  function add() {
    const last = value.stages.at(-1)!;
    const x = snap(last.x * 2 > max ? last.x / 2 : last.x * 2);
    value.stages.push({ x, y: x, color: control.colors ? COLORS[value.stages.length % COLORS.length]! : null });
  }
  function remove(i: number) {
    value.stages.splice(i, 1);
    if (value.active >= value.stages.length || value.active > i) value.active = Math.max(0, value.active - 1);
  }
  const now = $derived(value.stages[value.active] ?? value.stages[0]!);
  const c = (s: { color: string | null } | undefined) => s?.color ?? "var(--accent)";
  let w = $state(600);
  const marks = $derived([100, 200, 400, 800, 1600, 3200, 6400, 12800, 25600].filter((d) => d >= min && d <= max));
  const ticks = $derived(marks.filter((_, i) => i % Math.max(1, Math.ceil((marks.length * 46) / w)) === 0));
  /** Régua fina: dez divisões por dobra. */
  const fine = $derived(marks.slice(0, -1).flatMap((m) => Array.from({ length: 10 }, (_, k) => m + (m * k) / 10)).concat(marks.at(-1)!).filter((d) => d <= max));
  const readout = (el: HTMLElement) => count(el, () => ({ v: now.x, f: (n) => String(held >= 0 ? now.x : Math.round(n)) }));
  const pop = (el: HTMLElement) => { gsap.fromTo(el, { scale: 0.8, opacity: 0 }, { scale: 1, opacity: 1, duration: motion.d(D.micro), ease: "pop", clearProps: "transform,opacity" }); };
</script>

<div class="dpi" style:--c={c(now)}>
  <div class="read"><strong class="num" use:readout></strong><span class="dim">DPI</span><span class="stagename">{t("Estágio {n}", { n: value.active + 1 })}</span></div>
  <div class="track" bind:this={track} bind:clientWidth={w}>
    <svg class="rule" width="100%" height="16" aria-hidden="true">{#each fine as d (d)}<line x1={`${pos(d)}%`} x2={`${pos(d)}%`} y1="0" y2={marks.includes(d) ? 14 : 7} class:lit={d <= now.x} />{/each}</svg>
    <div class="line"><i style:width={`${pos(now.x)}%`} class:free={held < 0}></i></div>
    <span class="flash" bind:this={flash}></span>
    {#each ticks as d (d)}<span class="tick num" style:left={`${pos(d)}%`}>{d}</span>{/each}
    {#each value.stages as s, i (i)}
      <button class="knob" class:active={i === value.active} class:held={held === i} style:left={`${pos(s.x)}%`} style:--c={c(s)}
        role="slider" aria-label={t("Estágio {n}", { n: i + 1 })} aria-valuemin={min} aria-valuemax={max} aria-valuenow={s.x} onpointerdown={(e) => grab(e, i)} onkeydown={(e) => key(e, i)}><i></i></button>
    {/each}
  </div>
  <ul>
    {#each value.stages as s, i (i)}
      <li class:active={i === value.active} style:--c={c(s)} use:pop>
        <button class="use" aria-pressed={i === value.active} aria-label={`${t("Usar")}: ${t("Estágio {n}", { n: i + 1 })}`} onclick={() => (value.active = i)}><i></i></button>
        <input class="num" type="text" inputmode="numeric" value={String(s.x)} aria-label={`DPI, ${t("Estágio {n}", { n: i + 1 })}`} onfocus={() => (value.active = i)}
          onchange={(e) => { const n = Number(e.currentTarget.value); if (n > 0) setX(i, n); e.currentTarget.value = String(s.x); }} />
        {#if value.stages.length > min_stages}<button class="rm" aria-label={t("Remover estágio")} title={t("Remover estágio")} onclick={() => remove(i)}><Icon name="close" size={14} /></button>{/if}
      </li>
    {/each}
    {#if value.stages.length < max_stages}<li class="add"><button aria-label={t("Adicionar estágio")} title={t("Adicionar estágio")} onclick={add}><Icon name="plus" size={18} /></button></li>{/if}
  </ul>
</div>

<style>
  .dpi { min-width: 0; }
  .read { display: flex; align-items: baseline; gap: 9px; margin-bottom: 16px; }
  .read strong { font-size: clamp(38px, 4.4cqw, 66px); line-height: 1; font-stretch: 116%; font-weight: 700; letter-spacing: -0.03em; }
  .stagename { margin-left: auto; font-size: 14px; font-weight: 560; color: color-mix(in srgb, var(--c) 72%, var(--text)); }
  .track { position: relative; height: 74px; margin: 0 14px 12px; }
  .rule { position: absolute; top: 0; left: 0; overflow: visible; }
  line { stroke: var(--track); transition: stroke 0.14s; }
  .lit { stroke: color-mix(in srgb, var(--c) 78%, var(--text)); }
  .line { position: absolute; top: 28px; left: -8px; right: -8px; height: 4px; padding: 0 8px; border-radius: 4px; background: var(--track); }
  .line i { display: block; height: 100%; margin-left: -8px; padding-left: 8px; border-radius: 4px; background: linear-gradient(90deg, color-mix(in srgb, var(--c) 35%, transparent), var(--c)); box-sizing: content-box; }
  .line .free { transition: width 0.28s var(--ease); }
  .flash { position: absolute; top: -3px; width: 2px; height: 20px; margin-left: -1px; border-radius: 2px; background: var(--text); opacity: 0; transform-origin: 50% 0; }
  .tick { position: absolute; top: 50px; transform: translateX(-50%); color: var(--dim); font-size: 12px; }
  .knob { position: absolute; top: 30px; width: 36px; height: 36px; margin: -18px; display: grid; place-items: center; cursor: grab; touch-action: none; }
  .knob:not(.held) { transition: left 0.28s var(--ease); }
  .knob i { width: 16px; height: 16px; border-radius: 50%; background: var(--c); box-shadow: 0 0 0 3px var(--tile), 0 0 0 4.5px var(--c); transition: scale 0.16s var(--ease), box-shadow 0.16s; }
  .knob:hover i { scale: 1.14; }
  .knob.active { z-index: 1; }
  .knob.active i { scale: 1.3; box-shadow: 0 0 0 2.5px var(--tile), 0 0 0 4px var(--c), 0 0 22px 2px color-mix(in srgb, var(--c) 60%, transparent); }
  .knob.held { cursor: grabbing; }
  .knob.held i { scale: 1.55; }
  ul { display: grid; grid-template-columns: repeat(auto-fit, minmax(92px, 1fr)); gap: 8px; }
  li { position: relative; display: flex; align-items: center; height: 46px; padding: 0 4px 0 12px; border-radius: 11px; box-shadow: inset 0 0 0 1px var(--line); transition: box-shadow 0.16s, background 0.16s; }
  li.active { box-shadow: inset 0 0 0 1.5px var(--c); background: color-mix(in srgb, var(--c) 13%, transparent); }
  .use { display: grid; place-items: center; width: 24px; height: 32px; margin-left: -6px; }
  .use i { width: 10px; height: 10px; border-radius: 50%; background: var(--c); }
  input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; font-weight: 640; user-select: text; }
  li:focus-within { box-shadow: inset 0 0 0 1.5px var(--accent-text); }
  .rm { display: grid; place-items: center; width: 26px; height: 32px; color: var(--dim); opacity: 0; }
  li:hover .rm, .rm:focus-visible { opacity: 1; }
  .add { padding: 0; box-shadow: none; border: 1px dashed var(--line); }
  .add button { display: grid; place-items: center; width: 100%; height: 100%; color: var(--dim); }
  .add:hover button { color: var(--text); }
</style>
