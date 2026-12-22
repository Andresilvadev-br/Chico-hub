<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import type { View } from "../lib/model3d.ts";
  import { part, skinFor, skinsOf, type Model } from "../lib/models.ts";
  import { gsap, D, motion } from "../lib/motion.svelte.ts";
  import type { Device, Group } from "../lib/types.ts";
  import Icon from "./Icon.svelte";

  /** Modelo 3D do aparelho em exibição. O motor 3D e o arquivo só são carregados aqui. */
  let { device, model, small = false, onpick, onfail }: { device: Device; model: Model; /** Palco estreito: ficam só os botões essenciais; roda e duplo clique fazem o resto. */ small?: boolean; onpick: (g: Group) => void; onfail: () => void } = $props();
  let view = $state.raw<View | null>(null);
  let open = $state(false);
  let zoom = $state(1);
  let over = $state<string | null>(null);
  const keyboard = $derived(device.kind === "keyboard");
  const info = $derived(over ? part(over, keyboard) : null);
  const name = $derived(info ? t(info.label, info.key ? { k: info.key } : undefined) : "");

  function pick(id: string) {
    over = id;
    const g = part(id, keyboard)?.group;
    if (g && device.groups.includes(g)) onpick(g);
  }
  function mount(el: HTMLCanvasElement) {
    let gone = false;
    const id = model.id;
    const ro = new ResizeObserver(() => view?.size());
    void (async () => {
      try {
        const [{ model3d }, skins] = await Promise.all([import("../lib/model3d.ts"), skinsOf(id)]);
        if (gone) return;
        const v = await model3d(el, id, skinFor(skins, device.finish), { keyboard, accent: getComputedStyle(el).getPropertyValue("--accent").trim() || "#2f6bff", onhover: (x) => (over = x), onpick: pick, onzoom: (z) => (zoom = z), onlost: onfail });
        if (gone) return v.dispose();
        view = v;
        ro.observe(el);
        gsap.fromTo(el, { opacity: 0 }, { opacity: 1, duration: motion.d(D.open) });
      } catch { if (!gone) onfail(); }
    })();
    return { destroy() { gone = true; ro.disconnect(); gsap.killTweensOf(el); view?.dispose(); } };
  }
  $effect(() => { const f = device.finish, v = view; if (v) void skinsOf(model.id).then((s) => v.skin(skinFor(s, f))); });
  $effect(() => view?.open(open));
</script>

<div class="m3">
  <canvas use:mount tabindex="0" aria-label={t("Modelo 3D de {n}. Arraste ou use as setas para girar.", { n: device.model })}></canvas>
  {#if !view}<p class="wait dim" role="status">{t("Preparando o modelo 3D")}</p>{/if}
  {#if view && (info || !small)}<p class="name" class:dim={!info} aria-live="polite">{info ? name : t("Arraste para girar")}</p>{/if}
  <div class="tools" class:small>
    <button class="btn" aria-pressed={open} disabled={!view} onclick={() => (open = !open)}>{#if small}{open ? t("Juntar") : t("Separar")}{:else}{open ? t("Juntar peças") : t("Separar peças")}{/if}</button>
    <button class="btn icon more" aria-label={t("Voltar à posição inicial")} title={t("Voltar à posição inicial")} disabled={!view} onclick={() => view?.home()}><Icon name="undo" size={18} /></button>
    {#if zoom > 1}<button class="btn icon more" aria-label={t("Afastar")} title={t("Afastar")} onclick={() => view?.zoom(1 / 1.5)}><Icon name="minimize" size={18} /></button>{/if}
    <button class="btn icon more" aria-label={t("Aproximar")} title={t("Aproximar")} disabled={!view || zoom >= 4} onclick={() => view?.zoom(1.5)}><Icon name="plus" size={18} /></button>
  </div>
</div>

<style>
  .m3 { position: absolute; inset: 0; display: grid; }
  canvas { position: absolute; inset: 0 0 48px; width: 100%; height: calc(100% - 48px); opacity: 0; cursor: grab; touch-action: none; border-radius: var(--r); }
  canvas:active { cursor: grabbing; }
  .wait { place-self: center; }
  .name { position: absolute; top: 10px; left: 50%; translate: -50% 0; max-width: 90%; pointer-events: none; text-align: center; }
  .small .more { display: none; }
  .tools { position: absolute; right: 0; bottom: 0; display: flex; gap: 6px; }
</style>
