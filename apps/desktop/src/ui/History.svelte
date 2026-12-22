<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { gsap, motion } from "../lib/motion.svelte.ts";
  import type { BatterySample } from "../lib/types.ts";
  /** Uma série, um eixo: carga em % nos últimos dias. Sem leitura por mais de duas horas, a linha se interrompe. */
  let { data, days, locale }: { data: BatterySample[]; days: number; locale: string } = $props();
  let w = $state(600);
  let over = $state<BatterySample | null>(null);
  const H = 190, L = 38, R = 14, T = 10, B = 26;
  const end = $derived(Math.max(Date.now(), data.at(-1)?.at ?? 0));
  const start = $derived(end - days * 86_400_000);
  const x = (at: number) => L + ((at - start) / (end - start)) * (w - L - R);
  const y = (p: number) => T + (1 - p / 100) * (H - T - B);
  const shown = $derived(data.filter((d) => d.at >= start));
  const runs = $derived.by(() => {
    const out: BatterySample[][] = [];
    for (const d of shown) {
      const last = out.at(-1)?.at(-1);
      if (last && d.at - last.at < 7_200_000) out.at(-1)!.push(d);
      else out.push([d]);
    }
    return out;
  });
  const ticks = $derived.by(() => {
    const step = days <= 1 ? 6 * 3_600_000 : 86_400_000;
    const d = new Date(start);
    d.setHours(days <= 1 ? Math.ceil(d.getHours() / 6) * 6 : 24, 0, 0, 0);
    const out: number[] = [];
    for (let at = d.getTime(); at < end; at += step) out.push(at);
    return out;
  });
  /** Pelo menos 62 px por legenda, para não se sobreporem. */
  const every = $derived(Math.max(1, Math.ceil((ticks.length * 62) / (w - L - R))));
  const label = (at: number) => new Intl.DateTimeFormat(locale, days <= 1 ? { hour: "2-digit", minute: "2-digit" } : { weekday: "short", day: "numeric" }).format(at);
  const full = (at: number) => new Intl.DateTimeFormat(locale, { weekday: "short", day: "numeric", hour: "2-digit", minute: "2-digit" }).format(at);
  function move(e: PointerEvent) {
    const r = (e.currentTarget as SVGElement).getBoundingClientRect();
    const px = e.clientX - r.left;
    over = shown.reduce<BatterySample | null>((a, b) => (!a || Math.abs(x(b.at) - px) < Math.abs(x(a.at) - px) ? b : a), null);
  }
  const line = (r: BatterySample[]) => `M${r.map((d) => `${x(d.at).toFixed(1)} ${y(d.percent).toFixed(1)}`).join("L")}`;
  /** A linha se desenha ao entrar e ao trocar de período; redimensionar não repete. */
  function trace(el: SVGGElement) {
    $effect(() => {
      void days;
      if (motion.off) return;
      const lines = el.querySelectorAll(".run"), areas = el.querySelectorAll(".area");
      const tl = gsap.timeline()
        .fromTo(lines, { drawSVG: "0%" }, { drawSVG: "100%", duration: 0.75, ease: "move", clearProps: "strokeDasharray,strokeDashoffset" })
        .fromTo(areas, { opacity: 0 }, { opacity: 1, duration: 0.4, clearProps: "opacity" }, 0.35);
      return () => void tl.progress(1).kill();
    });
  }
  const uid = $props.id();
</script>

<div class="chart" bind:clientWidth={w}>
  <svg width={w} height={H} role="img" aria-label={t("Histórico de carga")} onpointermove={move} onpointerleave={() => (over = null)}>
    {#each [0, 50, 100] as p (p)}
      <line x1={L} x2={w - R} y1={y(p)} y2={y(p)} class="grid" /><text x={L - 8} y={y(p) + 4} text-anchor="end">{p}%</text>
    {/each}
    {#each ticks.filter((_, i) => i % every === 0) as at (at)}{#if x(at) > L + 14 && x(at) < w - R - 20}<text x={x(at)} y={H - 6} text-anchor="middle">{label(at)}</text>{/if}{/each}
    <defs><linearGradient id={`${uid}-g`} x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="var(--accent)" stop-opacity=".38" /><stop offset="1" stop-color="var(--accent)" stop-opacity="0" /></linearGradient></defs>
    <g use:trace>{#each runs as r (r[0]!.at)}
      {#if r.length > 1}<path class="area" fill={`url(#${uid}-g)`} d={`${line(r)}L${x(r.at(-1)!.at).toFixed(1)} ${H - B}L${x(r[0]!.at).toFixed(1)} ${H - B}Z`} /><path class="run" d={line(r)} />
      {:else}<circle cx={x(r[0]!.at)} cy={y(r[0]!.percent)} r="4" />{/if}
    {/each}</g>
    {#if over}<line x1={x(over.at)} x2={x(over.at)} y1={T} y2={H - B} class="cross" /><circle cx={x(over.at)} cy={y(over.percent)} r="5" />{/if}
  </svg>
  {#if over}
    <div class="tip" style:left={`${Math.min(w - 90, Math.max(90, x(over.at)))}px`}><strong class="num">{over.percent}%</strong>{#if over.charging} {t("Carregando")}{/if}<br /><span class="dim">{full(over.at)}</span></div>
  {/if}
  <table class="sr"><caption>{t("Histórico de carga")}</caption><tbody>{#each shown.slice(-60) as d (d.at)}<tr><td>{full(d.at)}</td><td>{d.percent}%</td></tr>{/each}</tbody></table>
</div>

<style>
  .chart { position: relative; min-width: 0; }
  svg { display: block; }
  text { fill: var(--dim); font-size: 12px; font-variant-numeric: tabular-nums; }
  .grid { stroke: var(--line); }
  .cross { stroke: var(--dim); }
  .run { fill: none; stroke: var(--accent-text); stroke-width: 2; stroke-linejoin: round; stroke-linecap: round; }
  circle { fill: var(--accent-text); stroke: var(--tile); stroke-width: 2; }
  .tip { position: absolute; top: -4px; transform: translateX(-50%); padding: 7px 11px; border-radius: 9px; background: var(--raised); box-shadow: var(--metal), var(--shadow); font-size: 13px; white-space: nowrap; pointer-events: none; }
</style>
