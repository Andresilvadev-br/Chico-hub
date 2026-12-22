<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { gsap } from "../lib/motion.svelte.ts";
  import { app } from "../lib/state.svelte.ts";
  import Dialog from "./Dialog.svelte";
  /** O prazo de verdade corre no motor em Rust; aqui só se mostra quanto falta. */
  let { seconds }: { seconds: number } = $props();
  // svelte-ignore state_referenced_locally
  let left = $state(seconds);
  $effect(() => {
    const end = Date.now() + seconds * 1000;
    const h = setInterval(() => (left = Math.max(0, Math.ceil((end - Date.now()) / 1000))), 200);
    return () => clearInterval(h);
  });
  // O prazo é informação, não enfeite: o anel anda mesmo com as animações desligadas.
  const ring = (el: SVGCircleElement) => { const tw = gsap.fromTo(el, { drawSVG: "100%" }, { drawSVG: "0%", duration: seconds, ease: "none" }); return { destroy: () => void tw.kill() }; };
  const end = (cmd: "keep" | "back") => void app.run(`screen.${cmd}`);
</script>

<Dialog title={t("Manter esta configuração de tela?")} onclose={() => end("back")}>
  <div class="row">
    <span class="ring"><svg width="64" height="64" viewBox="0 0 64 64" aria-hidden="true"><circle cx="32" cy="32" r="28" /><circle class="run" cx="32" cy="32" r="28" transform="rotate(-90 32 32)" use:ring /></svg><strong class="num">{left}</strong></span>
    <p>{t("Sem resposta, a tela volta sozinha ao que era antes.")}</p>
  </div>
  {#snippet actions()}
    <button class="btn quiet" onclick={() => end("back")}>{t("Voltar agora")}</button>
    <button class="btn primary" onclick={() => end("keep")}>{t("Manter")}</button>
  {/snippet}
</Dialog>

<style>
  .row { display: flex; align-items: center; gap: 18px; }
  .ring { position: relative; flex: none; display: grid; place-items: center; width: 64px; height: 64px; }
  svg { position: absolute; inset: 0; }
  circle { fill: none; stroke: var(--track); stroke-width: 4; }
  .run { stroke: var(--accent-text); stroke-linecap: round; }
  strong { font-size: 21px; }
</style>
