<script lang="ts">
  import { D, gsap, motion } from "../lib/motion.svelte.ts";
  /** Uma dica para o aplicativo inteiro: usa o `title` de cada elemento no lugar da dica do sistema. */
  let text = $state("");
  let box = $state<HTMLElement>();
  let host: HTMLElement | null = null;
  let timer = 0;
  function hide() {
    clearTimeout(timer);
    if (host?.dataset.tip && !host.title) host.title = host.dataset.tip;
    host = null;
    if (box) gsap.to(box, { opacity: 0, scale: 0.96, duration: motion.d(D.press) });
  }
  function over(e: Event) {
    const el = (e.target as Element).closest?.<HTMLElement>("[title], [data-tip]");
    if (el === host) return;
    hide();
    if (!el || el.closest("svg")) return;
    host = el;
    if (el.title) { el.dataset.tip = el.title; el.removeAttribute("title"); }
    const warm = box && Number(gsap.getProperty(box, "opacity")) > 0;
    timer = window.setTimeout(() => {
      if (!box || !el.isConnected) return;
      text = el.dataset.tip!;
      requestAnimationFrame(() => {
        if (!box || host !== el) return;
        const r = el.getBoundingClientRect(), b = { w: box.offsetWidth, h: box.offsetHeight };
        const above = r.bottom + b.h + 14 > innerHeight;
        const x = Math.min(innerWidth - b.w - 8, Math.max(8, r.left + r.width / 2 - b.w / 2));
        const y = above ? r.top - b.h - 8 : r.bottom + 8;
        gsap.fromTo(box, { x, y: y + (above ? 4 : -4), opacity: 0, scale: 0.96 }, { x, y, opacity: 1, scale: 1, duration: motion.d(D.hover) });
      });
    }, warm ? 40 : 420);
  }
</script>

<svelte:document onpointerover={over} onpointerdown={hide} onpointerleave={hide} onkeydown={hide} />
<div class="tipbox" bind:this={box} aria-hidden="true">{text}</div>

<style>
  .tipbox { position: fixed; left: 0; top: 0; z-index: 50; max-width: 320px; padding: 6px 11px; border-radius: 8px; background: var(--raised); box-shadow: var(--metal), 0 8px 24px rgb(0 0 0 / 0.4); font-size: 13px; font-weight: 540; pointer-events: none; opacity: 0; }
</style>
