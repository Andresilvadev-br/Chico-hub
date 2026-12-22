<script lang="ts" module>
  /** Todos têm dois traços, para um se transformar no outro sem quebrar. */
  const SHAPE = {
    search: "M10.5 4.5a6 6 0 1 1 0 12 6 6 0 0 1 0-12M15 15l5 5",
    missing: "M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16M8.500 12h7",
    down: "M12 4V15M7 10.500l5 5 5-5",
    verify: "M12 3.500l7 2.500v5.500c0 4.300-2.800 7.300-7 9-4.200-1.700-7-4.700-7-9V6zM9 12l2.200 2.200L15.200 10",
    install: "M5 8.500l7-4 7 4v7l-7 4-7-4zM5 8.500l7 4 7-4",
    done: "M12 3.500a8.500 8.500 0 1 1 0 17 8.500 8.500 0 0 1 0-17M8 12.500l2.800 2.800L16 10",
    reboot: "M18.500 9a7.500 7.500 0 1 0 .500 4.500M19 4.500V9.500H14",
    fail: "M12 4l9 15.500H3zM12 10v4.500",
  } as const;
  export type Step = keyof typeof SHAPE;
</script>

<script lang="ts">
  import { gsap, motion } from "../lib/motion.svelte.ts";
  /** `progress`: fração real; `null` com `busy` é espera sem medida, e o anel gira. */
  let { step, progress = null, busy = false }: { step: Step; progress?: number | null; busy?: boolean } = $props();
  const TONE: Record<Step, string> = { search: "var(--accent-text)", missing: "var(--dim)", down: "var(--accent-text)", verify: "var(--accent-text)", install: "var(--accent-text)", done: "var(--good)", reboot: "var(--warn)", fail: "var(--bad)" };
  function shape(el: SVGPathElement) {
    let first = true;
    $effect(() => {
      const d = SHAPE[step];
      if (first || motion.off) gsap.set(el, { attr: { d } });
      else gsap.to(el, { morphSVG: d, duration: 0.42, ease: "move" });
      first = false;
    });
    return { destroy: () => gsap.killTweensOf(el) };
  }
  function ring(el: SVGCircleElement) {
    $effect(() => { gsap.to(el, { drawSVG: `0% ${Math.round((progress ?? 0) * 1000) / 10}%`, duration: motion.d(0.25), ease: "none" }); });
    return { destroy: () => gsap.killTweensOf(el) };
  }
</script>

<span class="step" style:color={TONE[step]}>
  <svg class="ring" class:spin={busy && progress === null} viewBox="0 0 52 52" aria-hidden="true">
    <circle cx="26" cy="26" r="24" />
    {#if progress !== null}<circle class="run" cx="26" cy="26" r="24" transform="rotate(-90 26 26)" use:ring />{:else if busy}<circle class="run" cx="26" cy="26" r="24" stroke-dasharray="38 200" />{/if}
  </svg>
  <svg width="24" height="24" viewBox="0 0 24 24" aria-hidden="true"><path use:shape /></svg>
</span>

<style>
  .step { position: relative; display: grid; place-items: center; width: 52px; height: 52px; transition: color 0.3s; }
  .ring { position: absolute; inset: 0; border: 0; width: 100%; height: 100%; }
  .ring.spin { border: 0; animation: turn 1.1s linear infinite; }
  @keyframes turn { to { transform: rotate(1turn); } }
  circle { fill: none; stroke: color-mix(in srgb, var(--text) 12%, transparent); stroke-width: 2; }
  .run { stroke: currentColor; stroke-width: 2.500; stroke-linecap: round; }
  path { fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
</style>
