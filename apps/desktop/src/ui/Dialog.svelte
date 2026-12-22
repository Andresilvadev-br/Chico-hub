<script lang="ts">
  import type { Snippet } from "svelte";
  import { D, gsap, motion } from "../lib/motion.svelte.ts";
  let { title, onclose, children, actions }: { title: string; onclose: () => void; children: Snippet; actions: Snippet } = $props();
  const modal = (el: HTMLDialogElement) => {
    el.showModal();
    gsap.fromTo(el, { opacity: 0, y: motion.px(16), scale: motion.off ? 1 : 0.965, "--veil": 0 }, { opacity: 1, y: 0, scale: 1, "--veil": 0.6, duration: motion.d(D.open), clearProps: "transform" });
  };
  const shut = (el: HTMLElement) => {
    el.inert = true;
    const d = motion.d(D.micro);
    gsap.to(el, { opacity: 0, scale: 0.98, "--veil": 0, duration: d, ease: "leave" });
    return { duration: d * 1000 };
  };
</script>

<dialog use:modal out:shut|global oncancel={(e) => { e.preventDefault(); onclose(); }} aria-label={title}>
  <h2>{title}</h2>
  <div class="body">{@render children()}</div>
  <div class="acts">{@render actions()}</div>
</dialog>

<style>
  dialog { width: min(480px, calc(100vw - 48px)); max-height: calc(100vh - 48px); padding: 26px; border: 0; border-radius: 18px; background: linear-gradient(178deg, color-mix(in srgb, var(--raised) 92%, white), var(--raised) 40%); color: var(--text); box-shadow: var(--metal), var(--shadow); }
  dialog[open] { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; gap: 14px; }
  dialog::backdrop { background: rgb(0 0 0 / var(--veil, 0.6)); }
  h2 { font-size: 22px; }
  .body { overflow: auto; display: grid; gap: 10px; align-content: start; }
  .acts { display: flex; justify-content: flex-end; gap: 8px; margin-top: 8px; }
</style>
