<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { D, gsap, motion, pill } from "../lib/motion.svelte.ts";
  import type { Control, ScreenMode } from "../lib/types.ts";
  import Menu from "./Menu.svelte";
  let { control, value, onchange }: { control: Extract<Control, { type: "display_mode" }>; value: ScreenMode; onchange: (m: ScreenMode) => void } = $props();

  const size = $derived(control.sizes.find((s) => s.w === value.w && s.h === value.h) ?? control.sizes[0]!);
  const own = $derived(control.native);
  const isNative = (s: { w: number; h: number }) => !!own && s.w === own[0] && s.h === own[1];
  const RATIOS: [number, string][] = [[16 / 9, "16:9"], [16 / 10, "16:10"], [4 / 3, "4:3"], [5 / 4, "5:4"], [21.33 / 9, "21:9"], [21.5 / 9, "21:9"], [32 / 9, "32:9"], [3 / 2, "3:2"], [17 / 9, "17:9"]];
  function ratio(s: { w: number; h: number }) {
    const up = s.h > s.w, k = up ? s.h / s.w : s.w / s.h;
    const r = RATIOS.find(([v]) => Math.abs(v - k) < 0.025)?.[1];
    return r ? (up ? r.split(":").reverse().join(":") : r) : "";
  }
  const label = (s: { w: number; h: number }) => [`${s.w} × ${s.h}`, ratio(s), isNative(s) ? t("nativa") : ""].filter(Boolean).join(", ");
  /** Trocar a resolução mantém a taxa quando a nova também a aceita; senão, a maior abaixo dela. */
  function pick(key: string) {
    const s = control.sizes.find((x) => `${x.w}x${x.h}` === key)!;
    const hz = s.hz.includes(value.hz) ? value.hz : (s.hz.filter((h) => h <= value.hz).sort((a, b) => b - a)[0] ?? s.hz[0]!);
    onchange({ w: s.w, h: s.h, hz });
  }
  /** Moldura em escala: o tamanho novo é visto antes de aplicar. */
  function frame(el: HTMLElement) {
    let first = true;
    const largest = Math.max(...control.sizes.map((s) => Math.max(s.w, s.h)));
    $effect(() => {
      const to = { width: `${(value.w / largest) * 100}%`, aspectRatio: value.w / value.h };
      if (first || motion.off) gsap.set(el, to);
      else gsap.to(el, { ...to, duration: D.open, ease: "move" });
      first = false;
    });
    return { destroy: () => gsap.killTweensOf(el) };
  }
</script>

<div class="mode">
  <div class="view" aria-hidden="true"><div class="frame" use:frame><strong class="num">{value.w} × {value.h}</strong><span class="num">{value.hz} Hz</span></div></div>
  <div class="pick">
    <Menu label={t("Resolução")} value={`${size.w}x${size.h}`} options={control.sizes.map((s) => ({ value: `${s.w}x${s.h}`, label: label(s) }))} onselect={pick} />
    <div class="seg" role="radiogroup" aria-label={t("Taxa de atualização")} use:pill={() => [value.hz, size.w, size.h]}>
      {#each [...size.hz].sort((a, b) => a - b) as h (h)}<button role="radio" class="num" aria-checked={value.hz === h} onclick={() => onchange({ w: size.w, h: size.h, hz: h })}>{h} Hz</button>{/each}
    </div>
  </div>
</div>

<style>
  .mode { display: grid; grid-template-columns: minmax(150px, 0.8fr) minmax(0, 1fr); align-items: center; gap: 20px 28px; min-width: 0; }
  .view { display: grid; place-items: center; min-height: 128px; padding: 10px; border-radius: 12px; background: color-mix(in srgb, var(--bg) 45%, transparent); }
  .frame { display: grid; place-content: center; justify-items: center; min-width: 96px; max-width: 100%; max-height: 210px; border-radius: 7px; background: linear-gradient(150deg, color-mix(in srgb, var(--accent) 32%, var(--raised)), var(--raised) 70%); box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--text) 22%, transparent); white-space: nowrap; font-size: 13px; }
  .frame strong { font-size: 14px; }
  .pick .seg { display: grid; grid-template-columns: repeat(auto-fit, minmax(76px, 1fr)); }
  .pick { display: grid; gap: 12px; min-width: 0; }
  @container page (max-width: 912px) { .mode { grid-template-columns: minmax(0, 1fr); } }
</style>
