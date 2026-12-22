<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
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
    s.x = snap(d);
    if (!control.xy) s.y = s.x;
  };
  function grab(e: PointerEvent, i: number) {
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    value.active = i;
    const move = (ev: PointerEvent) => {
      const r = track.getBoundingClientRect();
      const raw = min * (max / min) ** Math.min(1, Math.max(0, (ev.clientX - r.left) / r.width));
      setX(i, raw >= 1000 ? Math.round(raw / 100) * 100 : raw);
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("lostpointercapture", () => el.removeEventListener("pointermove", move), { once: true });
  }
  function key(e: KeyboardEvent, i: number) {
    const d = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 10, PageDown: -10 }[e.key];
    if (!d) return;
    e.preventDefault();
    setX(i, value.stages[i]!.x + d * step);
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
  let w = $state(600);
  const marks = $derived([100, 200, 400, 800, 1600, 3200, 6400, 12800, 25600].filter((d) => d >= min && d <= max));
  const ticks = $derived(marks.filter((_, i) => i % Math.max(1, Math.ceil((marks.length * 46) / w)) === 0));
</script>

<div class="track" bind:this={track} bind:clientWidth={w}>
  <div class="line"></div>
  {#each ticks as d (d)}<span class="tick num" style:left={`${pos(d)}%`}>{d}</span>{/each}
  {#each value.stages as s, i (i)}
    <button class="knob" class:active={i === value.active} style:left={`${pos(s.x)}%`} style:--c={s.color ?? "var(--accent)"}
      role="slider" aria-label={t("Estágio {n}", { n: i + 1 })} aria-valuemin={min} aria-valuemax={max} aria-valuenow={s.x} onpointerdown={(e) => grab(e, i)} onkeydown={(e) => key(e, i)}></button>
  {/each}
</div>
<ul>
  {#each value.stages as s, i (i)}
    <li class:active={i === value.active} style:--c={s.color ?? "var(--accent)"}>
      <button class="use" aria-pressed={i === value.active} aria-label={`${t("Usar")}: ${t("Estágio {n}", { n: i + 1 })}`} onclick={() => (value.active = i)}><i></i></button>
      <input class="num" type="text" inputmode="numeric" value={String(s.x)} aria-label={`DPI, ${t("Estágio {n}", { n: i + 1 })}`}
        onchange={(e) => { const n = Number(e.currentTarget.value); if (n > 0) setX(i, n); e.currentTarget.value = String(s.x); }} />
      {#if value.stages.length > min_stages}<button class="rm" aria-label={t("Remover estágio")} title={t("Remover estágio")} onclick={() => remove(i)}><Icon name="close" size={14} /></button>{/if}
    </li>
  {/each}
  {#if value.stages.length < max_stages}<li class="add"><button aria-label={t("Adicionar estágio")} title={t("Adicionar estágio")} onclick={add}><Icon name="plus" size={18} /></button></li>{/if}
</ul>

<style>
  .track { position: relative; height: 58px; margin: 4px 14px 14px; }
  .line { position: absolute; top: 15px; left: -8px; right: -8px; height: 4px; border-radius: 4px; background: var(--track); }
  .tick { position: absolute; top: 36px; transform: translateX(-50%); color: var(--dim); font-size: 12px; }
  .tick::before { content: ""; position: absolute; left: 50%; top: -9px; height: 5px; border-left: 1px solid var(--track); }
  .knob { position: absolute; top: 17px; width: 18px; height: 18px; margin: -9px; border-radius: 50%; background: var(--c); border: 3px solid var(--tile); box-shadow: 0 0 0 1.5px var(--c); cursor: grab; touch-action: none; }
  .knob::before { content: ""; position: absolute; inset: -12px; }
  .knob.active { width: 26px; height: 26px; margin: -13px; z-index: 1; }
  .knob:active { cursor: grabbing; }
  ul { display: grid; grid-template-columns: repeat(auto-fit, minmax(92px, 1fr)); gap: 8px; }
  li { position: relative; display: flex; align-items: center; height: 46px; padding: 0 4px 0 12px; border-radius: 10px; border: 1px solid var(--line); }
  li.active { border-color: var(--c); background: color-mix(in srgb, var(--c) 13%, transparent); }
  .use { display: grid; place-items: center; width: 24px; height: 32px; margin-left: -6px; }
  .use i { width: 10px; height: 10px; border-radius: 50%; background: var(--c); }
  input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; font-weight: 640; user-select: text; }
  li:focus-within { border-color: var(--accent-text); }
  .rm { display: grid; place-items: center; width: 26px; height: 32px; color: var(--dim); opacity: 0; }
  li:hover .rm, .rm:focus-visible { opacity: 1; }
  .add { padding: 0; border-style: dashed; }
  .add button { display: grid; place-items: center; width: 100%; height: 100%; color: var(--dim); }
  .add:hover button { color: var(--text); }
</style>
