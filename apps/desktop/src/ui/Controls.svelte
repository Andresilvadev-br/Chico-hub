<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { app, text } from "../lib/state.svelte.ts";
  import type { Control, Device, DpiConfig, Group } from "../lib/types.ts";
  import DpiEditor from "./DpiEditor.svelte";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";
  import Toggle from "./Toggle.svelte";

  /** Ajustes reais de um aparelho. `only` mostra um grupo só; `extra` entra abaixo deles. */
  let { device, only, group, onready, extra }: { device: Device; only?: Group; group?: Group; onready?: (panel: HTMLElement) => void; extra?: import("svelte").Snippet } = $props();
  const NAMES: Record<Group, string> = {
    sensor: "Sensor", buttons: "Botões", power: "Energia", memory: "Memória", microphone: "Microfone", audio: "Áudio", lighting: "Iluminação", screen: "Tela",
  };
  const DRAWN = ["range", "choice", "toggle", "dpi_stages", "color"];
  let controls = $state<Control[]>([]);
  let draft = $state<Record<string, unknown>>({});
  let loaded = $state(false);
  let busy = $state(false);
  let undo = $state(false);
  let error = $state("");
  let panel: HTMLElement;

  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
  const locked = (c: Control) => c.access !== "read_write" && c.access !== "write";
  const changed = $derived(controls.filter((c) => !same(draft[c.id], c.value)));
  const groups = $derived([...new Set(controls.map((c) => c.group))]);
  function show(c: Control, v: unknown): string {
    if (v === null || v === undefined) return "–";
    if (c.type === "toggle") return t(v ? "Ligado" : "Desligado");
    if (c.type === "choice") return t(c.options.find((o) => o.value === v)?.label ?? String(v));
    if (c.type === "dpi_stages") { const d = v as DpiConfig; return String(d.stages[d.active]?.x); }
    if (c.type === "color") return String(v);
    return `${v} ${c.unit}`.trim();
  }
  function load(c: Control[]) {
    controls = c.filter((x) => DRAWN.includes(x.type) && (!only || x.group === only));
    draft = Object.fromEntries(controls.map((x) => [x.id, $state.snapshot(x.value)]));
  }
  async function write(f: () => Promise<Control[]>, back: boolean) {
    busy = true;
    error = "";
    try {
      load(await f());
      undo = back;
    } catch (e) {
      error = t(text(e));
    } finally {
      busy = false;
    }
  }
  const apply = () => write(() => app.api.apply(device.id, Object.fromEntries(changed.map((c) => [c.id, $state.snapshot(draft[c.id])]))), true);
  const restore = () => write(() => app.api.call<Control[]>("devices.restore", { device: device.id }), false);
  async function read() {
    error = "";
    loaded = false;
    try {
      load(await app.api.controls(device.id));
    } catch (e) {
      error = t(text(e));
    }
    loaded = true;
    await tick();
    onready?.(panel);
    if (group) panel.querySelector(`#g-${group}`)?.scrollIntoView({ block: "start" });
  }
  const startDpi = (c: Extract<Control, { type: "dpi_stages" }>): DpiConfig => {
    const x = Math.max(c.min, 800);
    return { active: 0, stages: Array.from({ length: Math.max(1, c.min_stages) }, () => ({ x, y: x, color: null })) };
  };
  $effect(() => { void device.id; void device.connected; void read(); });
</script>

<div class="panel" bind:this={panel} class:flat={!!only}>
  <div class="scroll">
    {#each groups as g (g)}
      <div class="sec" id={`g-${g}`}>
        {#if !only}<h2>{t(NAMES[g])}</h2>{/if}
        {#each controls.filter((c) => c.group === g) as c (c.id)}
          <fieldset class="ctl" class:block={c.type !== "toggle" && c.type !== "color"} disabled={locked(c) || busy}>
            <div class="txt"><h3>{t(c.label)}</h3>{#if c.help}<p class="dim">{t(c.help)}</p>{/if}</div>
            {#if c.type === "dpi_stages"}
              {#if draft[c.id]}<DpiEditor control={c} bind:value={draft[c.id] as DpiConfig} />
              {:else}<button class="btn" onclick={() => (draft[c.id] = startDpi(c))}>{t("Definir DPI")}</button>{/if}
            {:else if c.type === "range"}
              <Slider min={c.min} max={c.max} step={c.step} unit={c.unit} label={t(c.label)} bind:value={() => (draft[c.id] as number) ?? c.min, (v) => (draft[c.id] = v)} />
            {:else if c.type === "choice"}
              <div class="seg" role="radiogroup" aria-label={t(c.label)}>
                {#each c.options as o (o.value)}<button role="radio" class="num" aria-checked={draft[c.id] === o.value} onclick={() => (draft[c.id] = o.value)}>{t(o.label)}</button>{/each}
              </div>
            {:else if c.type === "color"}
              <label class="color"><input type="color" value={(draft[c.id] as string) ?? "#ffffff"} oninput={(e) => (draft[c.id] = e.currentTarget.value)} aria-label={t(c.label)} /><span class="num">{draft[c.id] ?? t("Escolher cor")}</span></label>
            {:else if c.type === "toggle"}
              <Toggle label={t(c.label)} on={draft[c.id] === true} onclick={() => (draft[c.id] = !draft[c.id])} />
            {/if}
            {#if c.note}<p class="note dim">{t(c.note)}</p>{/if}
          </fieldset>
        {/each}
      </div>
    {/each}
    {#if !loaded}
      <div class="sec wait"><span class="spin"></span><p class="dim">{t("Lendo o aparelho")}</p></div>
    {:else if !controls.length && !only}
      <div class="sec none"><h2>{t(device.connected ? "Sem ajustes disponíveis pelo CHICO HUB" : "Aparelho desconectado ou em repouso")}</h2>{#if device.note}<p class="dim">{t(device.note)}</p>{/if}</div>
    {/if}
    {@render extra?.()}
  </div>
  {#if changed.length || error || undo}
    <div class="apply">
      <div class="diff">
        {#if error}<span class="err" role="alert">{error}</span>{:else if changed.length}
          {#each changed as c (c.id)}<span>{t(c.label)} <span class="dim num">{show(c, c.value)}</span> → <strong class="num">{show(c, draft[c.id])}</strong></span>{/each}
        {:else}<span>{t("Gravado e conferido no aparelho")}</span>{/if}
      </div>
      {#if error && !controls.length}<button class="btn" onclick={read}>{t("Tentar de novo")}</button>
      {:else if undo && !changed.length}<button class="btn quiet" disabled={busy} onclick={restore}><Icon name="undo" size={18} />{t("Voltar ao que estava")}</button>
      {:else}
        <button class="btn quiet" disabled={busy} onclick={() => { error = ""; load(controls); }}>{t("Descartar")}</button>
        <button class="btn primary" disabled={busy || !changed.length} onclick={apply}>{t(busy ? "Aplicando" : "Aplicar")}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .panel { display: grid; grid-template-rows: minmax(0, 1fr) auto; gap: 12px; min-height: 0; min-width: 0; }
  .scroll { overflow: auto; min-height: 0; border-radius: var(--r); display: grid; align-content: start; gap: 14px; }
  .flat .scroll { border-radius: 0; }
  .flat .sec { padding: 0; background: none; }
  .ctl { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 12px 20px; min-width: 0; margin: 0; padding: 0; border: 0; }
  .ctl.block { grid-template-columns: minmax(0, 1fr); }
  .ctl > .btn { justify-self: start; }
  .txt p, .note { max-width: 62ch; font-size: 14px; }
  .note { grid-column: 1 / -1; }
  .wait { display: flex; align-items: center; gap: 14px; }
  .none { gap: 10px; }
  .color { display: flex; align-items: center; gap: 12px; cursor: pointer; }
  .color input { width: 46px; height: 32px; padding: 0; border: 1px solid var(--line); border-radius: 8px; background: none; cursor: pointer; }
  .color input::-webkit-color-swatch-wrapper { padding: 3px; }
  .color input::-webkit-color-swatch { border: 0; border-radius: 5px; }
  .apply { display: flex; align-items: center; gap: 10px; padding: 12px 14px 12px 20px; border-radius: var(--r); background: var(--raised); border: 1px solid var(--line); }
  .diff { flex: 1; display: flex; flex-wrap: wrap; gap: 2px 20px; min-width: 0; font-size: 14px; }
  .err { color: var(--bad); }
  @container page (max-width: 912px) { .apply { flex-wrap: wrap; justify-content: flex-end; padding: 12px 14px; } .diff { flex: 1 1 100%; max-height: 66px; overflow: auto; } }
</style>
