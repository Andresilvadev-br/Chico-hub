<script lang="ts">
  import { animate, stagger } from "@ultra-motion-x/web";
  import { onMount, tick } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { go } from "../lib/nav.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import type { Control, Device, DpiConfig, Finish, Group } from "../lib/types.ts";
  import DeviceArt, { FINISH } from "../ui/DeviceArt.svelte";
  import { photosOf } from "../lib/photo.ts";
  import DpiEditor from "../ui/DpiEditor.svelte";
  import Icon from "../ui/Icon.svelte";
  import Slider from "../ui/Slider.svelte";
  import Status from "../ui/Status.svelte";

  let { device, group }: { device: Device; group?: Group } = $props();
  const NAMES: Record<Group, string> = {
    sensor: "Sensor", buttons: "Botões", power: "Energia", memory: "Memória", microphone: "Microfone", audio: "Áudio", lighting: "Iluminação", screen: "Tela",
  };
  let controls = $state<Control[]>([]);
  let draft = $state<Record<string, unknown>>({});
  let loaded = $state(false);
  let busy = $state(false);
  let error = $state("");
  let panel: HTMLElement;

  let isPhoto = $state(false);
  const photos = $derived(photosOf(device));
  /** Com foto oficial, as cores são as que o fabricante vende; sem foto, as da ilustração. */
  const swatches = $derived((photos.length ? photos.map((p) => p.color) : Object.keys(FINISH).filter((k) => k !== "black" && k !== "default")) as Finish[]);
  const current = $derived(photos.length ? (photos.find((p) => p.color === device.finish)?.color ?? photos.find((p) => p.color === "black")?.color ?? photos[0]!.color) : device.finish);
  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
  const changed = $derived(controls.filter((c) => !same(draft[c.id], c.value)));
  const groups = $derived([...new Set(controls.map((c) => c.group))]);
  function show(c: Control, v: unknown): string {
    if (v === null || v === undefined) return "–";
    if (c.type === "toggle") return t(v ? "Ligado" : "Desligado");
    if (c.type === "choice") return c.options.find((o) => o.value === v)?.label ?? String(v);
    if (c.type === "dpi_stages") { const d = v as DpiConfig; return String(d.stages[d.active]?.x); }
    return `${v} ${c.unit}`;
  }
  function load(c: Control[]) {
    controls = c;
    draft = Object.fromEntries(c.map((x) => [x.id, $state.snapshot(x.value)]));
  }
  async function apply() {
    busy = true;
    error = "";
    try {
      load(await app.api.apply(device.id, Object.fromEntries(changed.map((c) => [c.id, $state.snapshot(draft[c.id])]))));
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
  function finish(f: Finish) {
    device.finish = f;
    void app.api.patchDevice(device.id, { finish: f });
  }
  onMount(async () => {
    try {
      load(await app.api.controls(device.id));
    } catch {
      error = t("O aparelho não respondeu");
    }
    loaded = true;
    await tick();
    animate([...panel.querySelectorAll(".sec")], { opacity: [0, 1], x: [24, 0] }, { spring: "standard", stagger: stagger(45) });
    if (group) panel.querySelector(`#g-${group}`)?.scrollIntoView({ block: "start" });
  });
</script>

<section class:wide={device.kind === "keyboard" || device.kind === "monitor"}>
  <div class="stage">
    <div class="top">
      <button class="btn icon" aria-label={t("Voltar")} title={t("Voltar")} onclick={() => go({ name: "home" })}><Icon name="back" /></button>
      <div><h1>{title(device)}</h1><p class="dim">{device.vendor}</p></div>
    </div>
    <span class="pic" data-umx-id={`art-${device.id}`}><DeviceArt kind={device.kind} finish={device.finish} layout={device.layout} vendor={device.vendor} model={device.model} bind:isPhoto /></span>
    <div class="foot">
      <Status {device} />
      {#if swatches.length > 1}
        <div class="sw" role="radiogroup" aria-label={t("Cor do aparelho")}>
          {#each swatches as k (k)}
            <button role="radio" aria-checked={current === k} aria-label={t(FINISH[k].label)} title={t(FINISH[k].label)} style:background={FINISH[k].swatch} onclick={() => finish(k)}></button>
          {/each}
        </div>
      {/if}
      <p class="credit dim">{isPhoto ? t("Foto: {v}", { v: device.vendor }) : t("Ilustração do tipo de aparelho, não do modelo exato.")}</p>
    </div>
  </div>

  <div class="panel" bind:this={panel}>
    <div class="scroll">
      {#each groups as g (g)}
        <div class="sec" id={`g-${g}`}>
          <h2>{t(NAMES[g])}</h2>
          {#each controls.filter((c) => c.group === g) as c (c.id)}
            <div class="ctl" class:block={c.type !== "toggle"}>
              <div class="txt"><h3>{c.label}</h3><p class="dim">{c.help}</p></div>
              {#if c.type === "dpi_stages"}
                <DpiEditor control={c} bind:value={draft[c.id] as DpiConfig} />
              {:else if c.type === "range"}
                <Slider min={c.min} max={c.max} step={c.step} unit={c.unit} label={c.label} bind:value={draft[c.id] as number} />
              {:else if c.type === "choice"}
                <div class="seg" role="radiogroup" aria-label={c.label}>
                  {#each c.options as o (o.value)}<button role="radio" class="num" aria-checked={draft[c.id] === o.value} onclick={() => (draft[c.id] = o.value)}>{o.label}</button>{/each}
                </div>
              {:else}
                <button class="tog" role="switch" aria-checked={draft[c.id] === true} aria-label={c.label} onclick={() => (draft[c.id] = !draft[c.id])}><i></i></button>
              {/if}
              {#if c.note}<p class="note dim">{c.note}</p>{/if}
            </div>
          {/each}
        </div>
      {/each}
      {#if loaded && !controls.length}
        <div class="sec"><h2>{t("Sem ajustes disponíveis pelo CHICO HUB")}</h2>{#if device.note}<p class="dim">{device.note}</p>{/if}</div>
      {/if}
    </div>
    {#if changed.length || error}
      <div class="apply">
        <div class="diff">
          {#if error}<span class="err" role="alert">{error}</span>{:else}
            {#each changed as c (c.id)}<span>{c.label} <span class="dim num">{show(c, c.value)}</span> → <strong class="num">{show(c, draft[c.id])}</strong></span>{/each}
          {/if}
        </div>
        <button class="btn quiet" disabled={busy} onclick={() => { error = ""; load(controls); }}>{t("Descartar")}</button>
        <button class="btn primary" disabled={busy || !changed.length} onclick={apply}>{t(busy ? "Aplicando" : "Aplicar")}</button>
      </div>
    {/if}
  </div>
</section>

<style>
  section { display: grid; grid-template-columns: minmax(300px, 0.72fr) minmax(0, 1fr); gap: var(--gap); height: 100%; }
  section.wide { grid-template-columns: minmax(360px, 1.05fr) minmax(0, 1fr); }
  .stage { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; gap: 16px; min-height: 0; padding: clamp(16px, 1.500vw, 28px); border-radius: var(--r); background: radial-gradient(80% 55% at 50% 52%, var(--tile-lit), var(--tile)); }
  .top { display: flex; align-items: center; gap: 14px; min-width: 0; }
  h1 { font-size: clamp(20px, 1.700vw, 32px); line-height: 1.15; }
  .pic { min-height: 0; filter: drop-shadow(0 26px 26px rgb(0 0 0 / 0.42)); }
  .foot { display: flex; align-items: center; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .credit { width: 100%; font-size: 13px; }
  .sw { display: flex; gap: 9px; }
  .sw button { width: 22px; height: 22px; border-radius: 50%; box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.18); }
  .sw [aria-checked="true"] { outline: 2px solid var(--text); outline-offset: 2px; }
  .panel { display: grid; grid-template-rows: minmax(0, 1fr) auto; gap: 12px; min-height: 0; }
  .scroll { overflow: auto; min-height: 0; border-radius: var(--r); display: grid; align-content: start; gap: 14px; }
  .sec { padding: clamp(16px, 1.500vw, 26px); border-radius: var(--r); background: var(--tile); display: grid; gap: 24px; }
  h2 { font-size: 20px; }
  h3 { font-size: 15px; font-stretch: 100%; font-weight: 620; letter-spacing: 0; }
  .ctl { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 12px 20px; }
  .ctl.block { grid-template-columns: minmax(0, 1fr); }
  .txt p, .note { max-width: 62ch; font-size: 14px; }
  .note { grid-column: 1 / -1; }
  .seg { display: flex; flex-wrap: wrap; gap: 6px; }
  .seg button { flex: 1 0 auto; min-height: 40px; padding: 0 13px; border-radius: 10px; border: 1px solid var(--line); font-weight: 560; white-space: nowrap; }
  .seg button:hover { border-color: color-mix(in srgb, var(--text) 35%, var(--line)); }
  .seg [aria-checked="true"] { background: var(--accent); border-color: transparent; color: var(--on-accent); }
  .tog { width: 48px; height: 28px; padding: 3px; border-radius: 20px; background: var(--track); transition: background 0.18s; }
  .tog i { display: block; width: 22px; height: 22px; border-radius: 50%; background: #fff; transition: transform 0.22s cubic-bezier(0.2, 0.9, 0.3, 1.25); }
  .tog[aria-checked="true"] { background: var(--accent); }
  .tog[aria-checked="true"] i { transform: translateX(20px); }
  .apply { display: flex; align-items: center; gap: 10px; padding: 12px 14px 12px 20px; border-radius: var(--r); background: var(--raised); border: 1px solid var(--line); }
  .diff { flex: 1; display: flex; flex-wrap: wrap; gap: 2px 20px; min-width: 0; font-size: 14px; }
  .err { color: var(--bad); }
</style>
