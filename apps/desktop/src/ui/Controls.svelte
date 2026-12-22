<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { D, draw, gsap, motion, pill, play, rise, shake } from "../lib/motion.svelte.ts";
  import { app, text } from "../lib/state.svelte.ts";
  import type { Control, Device, DpiConfig, Group, ScreenMode } from "../lib/types.ts";
  import ColorWheel from "./ColorWheel.svelte";
  import DpiEditor from "./DpiEditor.svelte";
  import Icon from "./Icon.svelte";
  import ModePicker from "./ModePicker.svelte";
  import Slider from "./Slider.svelte";
  import Toggle from "./Toggle.svelte";

  /** Ajustes reais de um aparelho. `only` mostra um grupo só; `extra` entra abaixo deles. */
  let { device, only, group, watch, onsee, extra, top }: { device: Device; only?: Group; group?: Group; /** Valores em edição, para prévias. */ watch?: (draft: Record<string, unknown>, dirty: boolean) => void; /** Grupo que está sendo lido. */ onsee?: (g: Group) => void; extra?: import("svelte").Snippet; top?: import("svelte").Snippet } = $props();
  const NAMES: Record<Group, string> = {
    sensor: "Sensor", buttons: "Botões", power: "Energia", memory: "Memória", microphone: "Microfone", audio: "Áudio", lighting: "Iluminação", screen: "Tela",
  };
  const DRAWN = ["range", "choice", "toggle", "dpi_stages", "color", "display_mode"];
  let controls = $state<Control[]>([]);
  let draft = $state<Record<string, unknown>>({});
  let loaded = $state(false);
  let busy = $state(false);
  let undo = $state(false);
  let done = $state(false);
  let error = $state("");
  let panel: HTMLElement;

  const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);
  const locked = (c: Control) => c.access !== "read_write" && c.access !== "write";
  /** Sem leitura do aparelho, a edição parte do valor de fábrica. */
  const start = (c: Control) => c.value ?? c.factory ?? null;
  const touched = $derived(controls.some((c) => !same(draft[c.id], start(c))));
  // Na primeira gravação de um aparelho que não deixa ler, tudo o que vai para ele aparece na lista.
  const changed = $derived(touched ? controls.filter((c) => !same(draft[c.id], c.value)) : []);
  const blind = $derived(controls.filter((c) => c.factory != null));
  const fresh = $derived(blind.some((c) => c.value === null));
  const groups = $derived([...new Set(controls.map((c) => c.group))]);
  function show(c: Control, v: unknown): string {
    if (v === null || v === undefined) return "–";
    if (c.type === "toggle") return t(v ? "Ligado" : "Desligado");
    if (c.type === "choice") return t(c.options.find((o) => o.value === v)?.label ?? String(v));
    if (c.type === "dpi_stages") { const d = v as DpiConfig; return c.value === null ? d.stages.map((s) => s.x).join(" / ") : String(d.stages[d.active]?.x); }
    if (c.type === "color") return String(v);
    if (c.type === "display_mode") { const m = v as ScreenMode; return `${m.w} × ${m.h}, ${m.hz} Hz`; }
    return `${v} ${c.unit}`.trim();
  }
  function load(c: Control[]) {
    controls = c.filter((x) => DRAWN.includes(x.type) && (!only || x.group === only));
    draft = Object.fromEntries(controls.map((x) => [x.id, $state.snapshot(start(x))]));
  }
  /** O último envio foi para ajustes que o aparelho não devolve. */
  let unread = $state(false);
  async function write(f: () => Promise<Control[]>, back: boolean, say = true) {
    busy = true;
    error = "";
    try {
      load(await f());
      undo = back;
      done = say;
      wave++;
    } catch (e) {
      error = t(text(e));
      await tick();
      const bar = panel.querySelector<HTMLElement>(".apply");
      if (bar) shake(bar);
    } finally {
      busy = false;
    }
  }
  const apply = () => {
    unread = changed.some((c) => c.access === "write");
    // Sem valor anterior conhecido não há para onde voltar.
    const back = changed.some((c) => c.value !== null);
    return write(() => app.api.apply(device.id, Object.fromEntries(changed.map((c) => [c.id, $state.snapshot(draft[c.id])]))), back);
  };
  const restore = () => write(() => app.api.call<Control[]>("devices.restore", { device: device.id }), false, false);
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
    const secs = [...panel.querySelectorAll<HTMLElement>(".sec")];
    if (!only) rise(secs, { x: 30, y: 0, delay: 0.1, each: 0.06, d: 0.46, key: "controls" });
    if (group) goto(group, true);
  }
  export function goto(g: Group, now = false) {
    const el = panel.querySelector<HTMLElement>(`#g-${g}`), box = panel.querySelector<HTMLElement>(".scroll");
    if (!el || !box) return;
    const y = Math.min(el.offsetTop - box.offsetTop, box.scrollHeight - box.clientHeight);
    if (now || motion.off) box.scrollTop = y;
    else gsap.to(box, { scrollTop: y, duration: D.page, ease: "move" });
    if (!motion.off) gsap.fromTo(el, { "--lit": 1 }, { "--lit": 0, duration: 0.9, delay: now ? 0.5 : 0.15 });
    onsee?.(g);
  }
  $effect(() => watch?.($state.snapshot(draft), changed.length > 0));
  /** Confirmação só depois de o aparelho reler e devolver o valor. */
  let wave = $state(0);
  function confirmed(el: HTMLElement) {
    play("applied", (tl) => tl.fromTo(el.querySelector("circle"), { scale: 0.4, opacity: 0, transformOrigin: "50% 50%" }, { scale: 1, opacity: 1, duration: 0.3, ease: "pop" }));
    draw(el.querySelector("path"), { d: 0.32, delay: 0.12 });
  }
  function bar(el: HTMLElement) {
    if (motion.off) return;
    gsap.fromTo(el, { y: 20, opacity: 0 }, { y: 0, opacity: 1, duration: D.open, clearProps: "transform,opacity" });
  }
  const startDpi = (c: Extract<Control, { type: "dpi_stages" }>): DpiConfig => {
    const x = Math.max(c.min, 800);
    return { active: 0, stages: Array.from({ length: Math.max(1, c.min_stages) }, () => ({ x, y: x, color: null })) };
  };
  // Alguns mouses só se identificam depois de mexidos: os ajustes entram quando o grupo surge.
  const ready = $derived(device.groups.join());
  $effect(() => { void device.id; void device.connected; void ready; if (device.kind === "monitor") void app.screens; void read(); });
</script>

<div class="panel" bind:this={panel} class:flat={!!only}>
  <div class="scroll">
    {@render top?.()}
    {#if loaded && blind.length}
      <p class="sec dim">{t(fresh ? "Este mouse não conta o que está gravado nele, então os valores abaixo são os de fábrica. A primeira vez que você aplicar grava todos eles no mouse, no lugar dos que estão lá." : "Este mouse não conta o que está gravado nele. Os valores abaixo são os últimos gravados pelo CHICO HUB.")}</p>
    {/if}
    {#each groups as g (g)}
      <div class="sec" id={`g-${g}`} onpointerenter={() => onsee?.(g)} role="presentation">
        {#if !only}<h2>{t(NAMES[g])}</h2>{/if}
        {#each controls.filter((c) => c.group === g) as c (c.id)}
          <fieldset class="ctl" class:block={c.type !== "toggle"} disabled={locked(c) || busy} class:locked={locked(c)}>
            <div class="txt"><h3>{t(c.label)}</h3>{#if c.help}<p class="dim">{t(c.help)}</p>{/if}</div>
            {#if c.type === "dpi_stages"}
              {#if draft[c.id]}<DpiEditor control={c} bind:value={draft[c.id] as DpiConfig} />
              {:else}<button class="btn" onclick={() => (draft[c.id] = startDpi(c))}>{t("Definir DPI")}</button>{/if}
            {:else if c.type === "range"}
              <Slider min={c.min} max={c.max} step={c.step} unit={c.unit} label={t(c.label)} bind:value={() => (draft[c.id] as number) ?? c.min, (v) => (draft[c.id] = v)} />
            {:else if c.type === "choice"}
              <div class="seg" role="radiogroup" aria-label={t(c.label)} use:pill={() => draft[c.id]}>
                {#each c.options as o (o.value)}<button role="radio" class="num" aria-checked={draft[c.id] === o.value} onclick={() => (draft[c.id] = o.value)}>{t(o.label)}</button>{/each}
              </div>
            {:else if c.type === "color"}
              <ColorWheel label={t(c.label)} value={draft[c.id] as string | null} onchange={(v) => (draft[c.id] = v)} />
            {:else if c.type === "display_mode"}
              {#if draft[c.id]}<ModePicker control={c} value={draft[c.id] as ScreenMode} onchange={(v) => (draft[c.id] = v)} />{/if}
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
  {#if changed.length || error || done}
    <div class="apply" class:good={done && !changed.length && !error} use:bar>
      <div class="diff">
        {#if error}<span class="err" role="alert">{error}</span>{:else if changed.length}
          {#each changed as c (c.id)}<span>{t(c.label)} {#if c.value !== null}<span class="dim num">{show(c, c.value)}</span> → {/if}<strong class="num">{show(c, draft[c.id])}</strong></span>{/each}
        {:else}{#key wave}<span class="done" use:confirmed><svg width="22" height="22" viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="11" /><path d="m7 12.500 3.500 3.500L17 8.500" /></svg>{t(unread ? "Enviado ao aparelho" : "Gravado e conferido no aparelho")}</span>{/key}{/if}
      </div>
      {#if error && !controls.length}<button class="btn" onclick={read}>{t("Tentar de novo")}</button>
      {:else if undo && !changed.length}<button class="btn quiet" disabled={busy} onclick={restore}><Icon name="undo" size={18} />{t("Voltar ao que estava")}</button>
      {:else if error || changed.length}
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
  .flat .sec { padding: 0; background: none; box-shadow: none; }
  .ctl { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 12px 20px; min-width: 0; margin: 0; padding: 0; border: 0; }
  .ctl.block { grid-template-columns: minmax(0, 1fr); }
  .ctl > .btn { justify-self: start; }
  .txt p, .note { max-width: 62ch; font-size: 14px; }
  .note { grid-column: 1 / -1; }
  .wait { display: flex; align-items: center; gap: 14px; }
  .none { gap: 10px; }
  .sec { position: relative; }
  .sec::after { content: ""; position: absolute; inset: 0; border-radius: inherit; box-shadow: inset 0 0 0 1.5px var(--accent-text); opacity: var(--lit, 0); pointer-events: none; }
  .done { display: inline-flex; align-items: center; gap: 10px; }
  .done circle { fill: color-mix(in srgb, var(--good) 22%, transparent); }
  .done path { fill: none; stroke: var(--good); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .apply { display: flex; align-items: center; gap: 10px; padding: 12px 14px 12px 20px; border-radius: var(--r); background: var(--raised); box-shadow: var(--metal), 0 -10px 40px rgb(0 0 0 / 0.25); }
  .diff { flex: 1; display: flex; flex-wrap: wrap; gap: 2px 20px; min-width: 0; font-size: 14px; }
  .err { color: var(--bad); }
  @container page (max-width: 912px) { .apply { flex-wrap: wrap; justify-content: flex-end; padding: 12px 14px; } .diff { flex: 1 1 100%; max-height: 66px; overflow: auto; } }
</style>
