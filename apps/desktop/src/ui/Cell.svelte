<script lang="ts">
  import { D, gsap, motion } from "../lib/motion.svelte.ts";
  import Icon from "./Icon.svelte";
  /** Carga desenhada em escala real. Em repouso nada se mexe; a corrente só corre enquanto carrega. */
  let { percent, charging }: { percent: number | null; charging: boolean } = $props();
  const tone = $derived(charging ? "var(--accent)" : percent === null ? "var(--track)" : percent <= 10 ? "var(--bad)" : percent <= 20 ? "var(--warn)" : "var(--good)");
  function fill(el: HTMLElement) {
    let first = true;
    $effect(() => {
      const scaleX = (percent ?? 0) / 100;
      gsap.to(el, { scaleX, duration: motion.d(first ? 0.9 : 0.5), delay: motion.d(first ? 0.15 : 0), ease: "move", ...(first && !motion.off ? { startAt: { scaleX: 0 } } : {}) });
      // Crítico: dois pulsos de aviso e para.
      if (percent !== null && percent <= 10 && !charging && !motion.off) gsap.fromTo(el, { opacity: 1 }, { opacity: 0.35, duration: 0.3, repeat: 3, yoyo: true, delay: 1, overwrite: false, clearProps: "opacity" });
      first = false;
    });
    return { destroy: () => gsap.killTweensOf(el) };
  }
  const plug = (el: HTMLElement) => { gsap.fromTo(el, { x: motion.px(-16), opacity: 0 }, { x: 0, opacity: 1, duration: motion.d(D.open), ease: "pop" }); };
</script>

<div class="cell" style:--c={tone} aria-hidden="true">
  <div class="case"><i class="fill" use:fill>{#if charging}<b></b>{/if}</i>{#each [25, 50, 75] as m (m)}<span style:left={`${m}%`}></span>{/each}</div>
  {#if charging}<em use:plug><Icon name="bolt" size={22} /></em>{/if}
</div>

<style>
  .cell { position: relative; display: flex; align-items: center; gap: 12px; width: 100%; }
  .case { position: relative; flex: 1; height: 30px; padding: 3px; border-radius: 10px; background: color-mix(in srgb, var(--bg) 55%, transparent); box-shadow: inset 0 1px 3px rgb(0 0 0 / 0.5), inset 0 0 0 1px color-mix(in srgb, var(--text) 9%, transparent); overflow: hidden; }
  .fill { position: relative; display: block; height: 100%; border-radius: 7px; transform-origin: 0 50%; overflow: hidden; background: linear-gradient(180deg, color-mix(in srgb, var(--c) 72%, white), var(--c) 45%, color-mix(in srgb, var(--c) 82%, black)); transition: background 0.3s; }
  .case span { position: absolute; top: 9px; bottom: 9px; width: 1px; background: rgb(0 0 0 / 0.35); }
  b { position: absolute; inset: 0; background: linear-gradient(100deg, transparent 30%, rgb(255 255 255 / 0.5) 50%, transparent 70%); animation: flow 1.9s linear infinite; }
  @keyframes flow { from { transform: translateX(-100%); } to { transform: translateX(100%); } }
  em { color: var(--accent-text); }
  :global([data-quality="eco"]) b { animation: none; opacity: 0; }
</style>
