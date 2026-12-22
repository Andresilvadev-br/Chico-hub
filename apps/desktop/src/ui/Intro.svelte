<script lang="ts">
  import { ParticleSystem } from "@ultra-motion-x/web";
  import { onMount } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { engine, Flip, gsap, motion, play, SplitText, stop } from "../lib/motion.svelte.ts";
  import Logo, { MARK } from "./Logo.svelte";

  /** O aplicativo já está pronto por baixo: a abertura nunca segura o carregamento e sai com qualquer toque. */
  let { ondone }: { ondone: () => void } = $props();
  let root: HTMLElement;
  let dust: HTMLCanvasElement;
  let tl: gsap.core.Timeline | null = null;

  onMount(() => {
    const q = (s: string) => root.querySelector<SVGElement & HTMLElement>(s)!;
    let field: ParticleSystem | undefined;
    if (motion.at("balanced")) {
      dust.width = innerWidth;
      dust.height = innerHeight;
      field = new ParticleSystem(dust, { engine: engine(), capacity: 180, color: "#8fb1ff", blend: "lighter", forces: [{ kind: "drag", coefficient: 0.6 }, { kind: "turbulence", strength: 14, scale: 0.006 }] });
      const e = field.emitter({ x: innerWidth / 2, y: innerHeight / 2, rate: 34, spread: Math.PI * 2, speed: [20, 90], life: [0.9, 2], size: [0.6, 1.8] });
      gsap.delayedCall(1.5, () => field?.setEmitter(e, { active: false }));
    }
    const name = SplitText.create(q(".name"), { type: "chars", aria: "none" });
    const home = document.querySelector("nav .brandmark");
    const mark = q(".mark");
    tl = play("intro", (tl) => {
      tl.fromTo(q(".glow"), { opacity: 0, scale: 0.5 }, { opacity: 0.9, scale: 1, duration: 1, ease: "power2.out" }, 0)
        // A luz percorre o traço do C; atrás dela o contorno das placas se desenha.
        .set(q(".spark"), { opacity: 1 }, 0.2)
        .to(q(".spark"), { motionPath: { path: q(".trace") as unknown as SVGPathElement, align: q(".trace") as unknown as SVGPathElement, alignOrigin: [0.5, 0.5] }, duration: 0.74, ease: "move" }, 0.2)
        .fromTo(root.querySelectorAll(".wire path"), { drawSVG: "0%" }, { drawSVG: "100%", duration: 0.66, stagger: 0.07, ease: "move" }, 0.24)
        .to(q(".spark"), { opacity: 0, scale: 3.4, transformOrigin: "50% 50%", duration: 0.24 }, 0.9)
        // As placas entram pelos cortes e travam uma na outra.
        .fromTo(q(".spine"), { x: -9, y: -9, opacity: 0 }, { x: 0, y: 0, opacity: 1, duration: 0.36, ease: "move" }, 0.72)
        .fromTo(q(".base"), { x: 9, y: 9, opacity: 0 }, { x: 0, y: 0, opacity: 0.62, duration: 0.36, ease: "move" }, 0.8)
        .fromTo(q(".core"), { scale: 0.2, rotation: -45, opacity: 0, transformOrigin: "50% 50%" }, { scale: 1, rotation: 0, opacity: 1, duration: 0.42, ease: "pop" }, 0.94)
        .fromTo(q(".shard"), { x: 20, y: -20, opacity: 0 }, { x: 0, y: 0, opacity: 1, duration: 0.24, ease: "leave" }, 1.1)
        .to(root.querySelectorAll(".wire path"), { opacity: 0, duration: 0.3 }, 1.2)
        .fromTo(q(".glow"), { scale: 1 }, { scale: 1.16, duration: 0.16, repeat: 1, yoyo: true, ease: "power2.out", immediateRender: false }, 1.33)
        .fromTo(q(".shine"), { xPercent: -130 }, { xPercent: 130, duration: 0.7, ease: "power2.inOut" }, 1.24)
        .from(name.chars, { yPercent: 70, opacity: 0, duration: 0.5, stagger: 0.03 }, 1.18)
        .fromTo(q(".name"), { letterSpacing: "0.34em" }, { letterSpacing: "0.14em", duration: 1, ease: "out" }, 1.18)
        .addLabel("exit", 2.24)
        .to(q(".name"), { opacity: 0, duration: 0.22, ease: "leave" }, "exit")
        .to([q(".glow"), dust], { opacity: 0, duration: 0.4 }, "exit")
        .to(q(".back"), { opacity: 0, duration: 0.5, ease: "power2.inOut" }, "exit+=0.08");
      if (home) tl.add(() => { gsap.set(home, { opacity: 0 }); }, 0).add(Flip.fit(mark, home, { scale: true, duration: 0.6, ease: "move" }) as gsap.core.Tween, "exit").set(home, { clearProps: "opacity" });
      tl.add(() => ondone(), "exit+=0.1");
    }, 9, () => (gone = true));
    return () => { stop("intro"); field?.destroy(); if (home) gsap.set(home, { clearProps: "opacity" }); };
  });
  let gone = $state(false);
  /** Pular vai direto à saída, sem corte seco. */
  function skip() {
    if (tl && tl.time() < tl.labels["exit"]!) tl.seek("exit", false);
  }
</script>

<svelte:window onkeydown={skip} />
{#if !gone}
  <div class="intro" bind:this={root} onpointerdown={skip} role="presentation">
    <div class="back"></div>
    <div class="glow"></div>
    <canvas bind:this={dust}></canvas>
    <div class="center">
      <div class="mark"><Logo size={132} /><svg class="tip" viewBox="0 0 64 64"><g class="wire">{#each [MARK.spine, MARK.base, MARK.shard, MARK.core] as d (d)}<path {d} />{/each}</g><path class="trace" d={MARK.trace} fill="none" /><circle class="spark" r="3.400" fill="#dbe6ff" opacity="0" /></svg><span class="metal"><i class="shine"></i></span></div>
      <p class="name">CHICO HUB</p>
    </div>
    <span class="sr">{t("Aperte qualquer tecla para pular")}</span>
  </div>
{/if}

<style>
  .intro { position: fixed; inset: 0; z-index: 60; overflow: hidden; color: #f3f5f8; }
  .back { position: absolute; inset: 0; background: #020304; }
  canvas { position: absolute; inset: 0; }
  .glow { position: absolute; left: 50%; top: 50%; width: 900px; height: 900px; margin: -450px; border-radius: 50%; background: radial-gradient(closest-side, rgb(47 107 255 / 0.3), rgb(47 107 255 / 0.08) 45%, transparent); opacity: 0; }
  .center { position: absolute; inset: 0; display: grid; place-content: center; justify-items: center; gap: 34px; }
  .mark { position: relative; width: 132px; height: 132px; transform-origin: 0 0; }
  .mark .tip { position: absolute; inset: 0; overflow: visible; }
  .wire path { fill: none; stroke: #7fc4ff; stroke-width: 0.5; }
  /* O reflexo só existe sobre o símbolo: a máscara é o próprio desenho. */
  .metal { position: absolute; inset: 0; overflow: hidden; mix-blend-mode: overlay; mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Cpath d='M21 3H45L33 15H26L15 26V38L19 42L10.500 50.500L3 43V21ZM49.500 3H52L61 12L51.500 21.500L45 15H37.500ZM22 45L26 49H45L51.500 42.500L61 52L52 61H21L13.500 53.500ZM22 25L25.500 21H31V28.500H40V21H49V39L45.500 43H40V35.500H31V43H22Z'/%3E%3C/svg%3E") center / contain no-repeat; }
  .shine { position: absolute; inset: 0; background: linear-gradient(105deg, transparent 32%, #fff 50%, transparent 68%); transform: translateX(-130%); }
  .name { margin: 0; font-size: 34px; font-stretch: 125%; font-weight: 720; letter-spacing: 0.14em; text-indent: 0.14em; white-space: nowrap; }
</style>
