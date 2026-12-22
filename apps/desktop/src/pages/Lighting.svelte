<script lang="ts">
  import { light } from "../lib/ambient.ts";
  import { t } from "../lib/i18n.svelte.ts";
  import { D, gsap, motion, pill } from "../lib/motion.svelte.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import Controls from "../ui/Controls.svelte";
  import DeviceArt from "../ui/DeviceArt.svelte";
  import VirtualKeyboard from "../ui/VirtualKeyboard.svelte";

  const list = $derived(app.devices.filter((d) => d.groups.includes("lighting")));
  let sel = $state("");
  const d = $derived(list.find((x) => x.id === sel) ?? list[0]);
  let draft = $state<Record<string, unknown>>({});
  let dirty = $state(false);
  const color = $derived(Object.values(draft).find((v): v is string => typeof v === "string" && /^#[0-9a-f]{6}$/i.test(v)));
  const lit = $derived(color ? { color, brightness: Number(draft.brightness ?? 255) / 255, speed: Number(draft.speed ?? 100) / 255 } : undefined);
  // A sala acompanha a cor escolhida.
  $effect(() => { if (lit) light({ x: 0.3, y: 0.45, size: 1.3, color: lit.color, power: 0.25 + lit.brightness * 0.6 }); });
  const swap = (el: HTMLElement) => { gsap.fromTo(el, { opacity: 0, y: motion.px(8) }, { opacity: 1, y: 0, duration: motion.d(D.micro), clearProps: "transform,opacity" }); };
</script>

<section class="page">
  <header><h1>{t("Iluminação")}</h1>
    {#if list.length > 1}<div class="seg" role="radiogroup" aria-label={t("Aparelho")} use:pill={() => d?.id}>{#each list as x (x.id)}<button role="radio" aria-checked={d?.id === x.id} onclick={() => { draft = {}; sel = x.id; }}>{title(x)}</button>{/each}</div>{/if}
  </header>
  {#if d}
    {#key d.id}
      <div class="scroll rig">
        <div class="see">
          <div class="cap"><div><h2>{title(d)}</h2><p class="dim">{d.vendor}</p></div>
            {#key dirty}<span class="tag" class:dirty use:swap><i style:background={color}></i>{t(dirty ? "Prévia na tela, ainda não gravada" : "Gravado no aparelho")}</span>{/key}</div>
          {#if d.kind === "keyboard" && d.layout}<VirtualKeyboard device={d} light={lit} />
          {:else}<div class="pic" style:--glow={color ?? "transparent"} style:--b={lit?.brightness ?? 0}><DeviceArt kind={d.kind} finish={d.finish} vendor={d.vendor} model={d.model} layout={d.layout} /></div>{/if}
        </div>
        <div class="set"><Controls device={d} only="lighting" watch={(v, c) => { draft = v; dirty = c; }} /></div>
      </div>
    {/key}
  {:else}
    <div class="empty"><h2>{t("Nenhum aparelho com luz controlável")}</h2><p class="dim">{t("Aparelhos cuja iluminação o CHICO HUB sabe controlar aparecem aqui. Nos demais, a luz fica no software do fabricante.")}</p></div>
  {/if}
</section>

<style>
  .page .rig { grid-template-columns: minmax(0, 1.55fr) minmax(320px, 1fr); align-items: start; gap: clamp(20px, 2.4vw, 44px); }
  .see { display: grid; gap: 14px; min-width: 0; align-content: start; }
  .cap { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 20px; }
  h2 { font-size: 22px; }
  .tag { display: inline-flex; align-items: center; gap: 9px; height: 32px; padding: 0 14px; border-radius: 10px; background: var(--surface); box-shadow: var(--metal); font-size: 14px; }
  .tag i { width: 11px; height: 11px; border-radius: 50%; }
  .tag.dirty { box-shadow: var(--metal), 0 0 0 1px var(--accent-text); }
  .set { padding: clamp(16px, 1.500vw, 26px); border-radius: var(--r); background: var(--surface); box-shadow: var(--metal); min-width: 0; }
  .pic { position: relative; height: clamp(240px, 52vh, 620px); }
  .pic::before { content: ""; position: absolute; inset: 6%; border-radius: 50%; background: radial-gradient(closest-side, var(--glow), transparent); opacity: calc(var(--b) * 0.55); transition: opacity 0.2s; }
  @container page (max-width: 1012px) { .page .rig { grid-template-columns: minmax(0, 1fr); } .pic { height: 220px; } }
</style>
