<script lang="ts" module>
  /** Matiz 0–360 e saturação 0–1; o brilho é um ajuste separado no aparelho. */
  export function toHex(h: number, s: number) {
    const f = (n: number) => { const k = (n + h / 60) % 6; return Math.round(255 * (1 - s * Math.max(0, Math.min(k, 4 - k, 1)))).toString(16).padStart(2, "0"); };
    return `#${f(5)}${f(3)}${f(1)}`;
  }
  export function fromHex(x: string): [number, number] {
    const [r, g, b] = [1, 3, 5].map((i) => parseInt(x.slice(i, i + 2), 16) / 255) as [number, number, number];
    const v = Math.max(r, g, b), d = v - Math.min(r, g, b);
    if (!d) return [0, 0];
    const h = v === r ? ((g - b) / d + 6) % 6 : v === g ? (b - r) / d + 2 : (r - g) / d + 4;
    return [h * 60, d / v];
  }
</script>

<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import Slider from "./Slider.svelte";
  let { value, label, onchange }: { value: string | null; label: string; onchange: (v: string) => void } = $props();
  let hs = $state<[number, number]>([220, 0.8]);
  // O valor pode mudar por fora (perfil, desfazer); a própria escolha não volta para não perder precisão.
  $effect(() => { if (value && value.toLowerCase() !== toHex(...hs)) hs = fromHex(value); });
  const hex = $derived(value ? toHex(...hs) : null);
  const send = (h: number, s: number) => { hs = [((h % 360) + 360) % 360, Math.min(1, Math.max(0, s))]; onchange(toHex(...hs)); };
  const QUICK = ["#ffffff", "#ff3b30", "#ff9500", "#ffd60a", "#30d158", "#40c8e0", "#2f6bff", "#bf5af2", "#ff375f"];
  let held = $state(false);
  function grab(e: PointerEvent) {
    const el = e.currentTarget as HTMLElement;
    el.setPointerCapture(e.pointerId);
    held = true;
    const r = el.getBoundingClientRect();
    const at = (ev: PointerEvent) => {
      const x = ev.clientX - r.left - r.width / 2, y = ev.clientY - r.top - r.height / 2;
      send((Math.atan2(x, -y) * 180) / Math.PI, Math.hypot(x, y) / (r.width / 2));
    };
    at(e);
    el.addEventListener("pointermove", at);
    el.addEventListener("lostpointercapture", () => { held = false; el.removeEventListener("pointermove", at); }, { once: true });
  }
  const a = $derived((hs[0] * Math.PI) / 180);
</script>

<div class="cw" role="group" aria-label={label} style:--now={hex ?? "transparent"}>
  <div class="disc" class:held onpointerdown={grab} role="presentation"><i style:left={`${50 + Math.sin(a) * hs[1] * 50}%`} style:top={`${50 - Math.cos(a) * hs[1] * 50}%`}></i></div>
  <div class="side">
    <div class="now"><span></span><input class="field num" value={hex ?? ""} placeholder={t("Escolher cor")} aria-label={`${label}, hex`} maxlength="7" spellcheck="false" onchange={(e) => { const v = e.currentTarget.value.trim().replace(/^#?/, "#"); if (/^#[0-9a-f]{6}$/i.test(v)) send(...fromHex(v)); e.currentTarget.value = hex ?? ""; }} /></div>
    <Slider label={t("Matiz")} min={0} max={359} unit="°" color="var(--now)" bind:value={() => Math.round(hs[0]), (v) => send(v, hs[1])} />
    <Slider label={t("Saturação")} color="var(--now)" bind:value={() => Math.round(hs[1] * 100), (v) => send(hs[0], v / 100)} />
    <div class="quick">{#each QUICK as q (q)}<button aria-label={q} aria-pressed={hex === q} style:background={q} onclick={() => send(...fromHex(q))}></button>{/each}</div>
  </div>
</div>

<style>
  .cw { display: grid; grid-template-columns: clamp(138px, 34cqw - 208px, 230px) minmax(0, 1fr); align-items: center; gap: clamp(14px, 2.4cqw, 36px); }
  .disc { position: relative; aspect-ratio: 1; border-radius: 50%; cursor: crosshair; touch-action: none; background: radial-gradient(closest-side, #fff, transparent), conic-gradient(#f00, #ff0, #0f0, #0ff, #00f, #f0f, #f00); box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.12), 0 0 34px -12px var(--now); transition: box-shadow 0.28s; }
  .disc i { position: absolute; width: 24px; height: 24px; margin: -12px; border-radius: 50%; background: var(--now); border: 3px solid #fff; box-shadow: 0 2px 8px rgb(0 0 0 / 0.5); transition: scale 0.14s var(--ease); }
  .disc:not(.held) i { transition: scale 0.14s var(--ease), left 0.28s var(--ease), top 0.28s var(--ease); }
  .held i { scale: 1.3; }
  .side { display: grid; gap: 12px; min-width: 0; }
  .now { display: flex; align-items: center; gap: 12px; }
  .now span { width: 40px; height: 40px; border-radius: 10px; background: var(--now); box-shadow: var(--metal); }
  .now input { width: 124px; font-weight: 600; text-transform: uppercase; }
  .quick { display: flex; flex-wrap: wrap; gap: 9px; }
  .quick button { width: 26px; height: 26px; border-radius: 50%; box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.2); }
  .quick button:hover { scale: 1.12; }
  .quick [aria-pressed="true"] { outline: 2px solid var(--text); outline-offset: 2px; }
  @container page (max-width: 772px) { .cw { grid-template-columns: minmax(0, 1fr); justify-items: center; } .side { width: 100%; } .disc { width: 170px; } }
</style>
