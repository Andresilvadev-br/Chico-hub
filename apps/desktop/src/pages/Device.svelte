<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { go } from "../lib/nav.ts";
  import { KIND } from "../lib/kinds.ts";
  import { finishesOf, modelOf, skinsOf } from "../lib/models.ts";
  import { knownModels, photosOf } from "../lib/photo.ts";
  import { app, text, title } from "../lib/state.svelte.ts";
  import type { Device, Finish, Group } from "../lib/types.ts";
  import Controls from "../ui/Controls.svelte";
  import { FINISH } from "../ui/DeviceArt.svelte";
  import Icon from "../ui/Icon.svelte";
  import Stage from "../ui/Stage.svelte";
  import VirtualKeyboard from "../ui/VirtualKeyboard.svelte";
  import Menu from "../ui/Menu.svelte";
  import Status from "../ui/Status.svelte";

  let { device, group }: { device: Device; group?: Group } = $props();
  let isPhoto = $state(false);
  let solid = $state(false);
  const model = $derived(modelOf(device));
  /** Cores que o modelo 3D tem. */
  let only3d = $state<Finish[]>([]);
  $effect(() => { const m = model; only3d = []; if (m) void skinsOf(m.id).then((s) => { if (m === model) only3d = finishesOf(s); }); });
  const photos = $derived(photosOf(device));
  /** Com foto oficial, as cores são as que o fabricante vende; sem foto, as da ilustração. */
  const swatches = $derived((solid && model ? only3d : photos.length ? photos.map((p) => p.color) : model ? only3d : Object.keys(FINISH).filter((k) => k !== "black" && k !== "default")) as Finish[]);
  const current = $derived(solid && model ? (only3d.includes(device.finish) ? device.finish : only3d.includes("black") ? "black" : only3d[0]) : photos.length ? (photos.find((p) => p.color === device.finish)?.color ?? photos.find((p) => p.color === "black")?.color ?? photos[0]!.color) : only3d.length && !only3d.includes(device.finish) ? only3d[0]! : device.finish);
  function finish(f: Finish) {
    device.finish = f;
    void app.api.patchDevice(device.id, { finish: f });
  }
  async function patch(p: Partial<Pick<Device, "nickname" | "model" | "kind">>) {
    try { await app.api.patchDevice(device.id, p); } catch (e) { app.say(text(e), true); }
  }
  /** Só quem não foi reconhecido pelo catálogo nem se apresentou pode ser corrigido à mão. */
  const fixable = $derived(device.vid !== null && device.kind !== "monitor" && !device.candidates.length && (device.identification === "system" || device.identification === "user"));
  const KINDS = ["mouse", "keyboard", "headset", "microphone", "controller", "webcam", "mousepad"] as const;
  const named = $derived(`${device.vendor} ${device.model}`);
  const models = $derived(fixable ? knownModels(device.kind) : []);
  const hex = (n: number | null) => (n === null ? "" : n.toString(16).toUpperCase().padStart(4, "0"));
  const SOURCE = { device: "Informado pelo próprio aparelho", catalog: "Catálogo do CHICO HUB", system: "Nome dado pelo Windows", user: "Confirmado por você", ambiguous: "Mais de um modelo possível" };
  const facts = $derived(([
    ["Identificação", t(SOURCE[device.identification])],
    ["O aparelho diz ser", device.announced ?? null],
    ["VID:PID", device.vid === null ? null : `${hex(device.vid)}:${hex(device.pid)}`],
    ["Firmware", device.firmware],
    ["Número de série", device.serial],
    ["Driver", [device.driver.provider?.startsWith("(") ? null : device.driver.provider, device.driver.version].filter(Boolean).join(" ") || null],
  ] as [string, string | null][]).filter((f) => f[1]));
  let seen = $state<Group>();
  let panel: Controls;
  /** Cores do teclado em edição, para a prévia acompanhar antes de aplicar. */
  let draft = $state<Record<string, unknown>>({});
  const light = $derived(typeof draft.color === "string" ? { color: draft.color, brightness: Number(draft.brightness ?? 255) / 255, speed: Number(draft.speed ?? 100) / 255 } : undefined);
  const pick = (g: Group) => (g === "audio" ? go({ name: "audio" }) : panel.goto(g));
</script>

<section class:wide={device.kind === "keyboard" || device.kind === "monitor"}>
  <div class="show">
    <div class="top">
      <button class="btn icon" aria-label={t("Voltar")} title={t("Voltar")} onclick={() => go({ name: "home" })}><Icon name="back" /></button>
      <div><p class="dim">{device.vendor}</p><h1>{title(device)}</h1></div>
    </div>
    <Stage {device} active={seen} onpick={pick} bind:isPhoto bind:solid />
    <div class="foot">
      <Status {device} />
      {#if swatches.length > 1}
        <div class="sw" role="radiogroup" aria-label={t("Cor do aparelho")}>
          {#each swatches as k (k)}
            <button role="radio" aria-checked={current === k} aria-label={t(FINISH[k].label)} title={t(FINISH[k].label)} style:background={FINISH[k].swatch} onclick={() => finish(k)}></button>
          {/each}
        </div>
      {/if}
      <p class="credit dim">{solid && model ? t(model.guess ? "Modelo 3D feito pelo CHICO HUB a partir das fotos oficiais. A parte de baixo é aproximada." : "Modelo 3D feito pelo CHICO HUB a partir das fotos oficiais.") : isPhoto ? t("Foto: {v}", { v: device.vendor }) : t("Ilustração do tipo de aparelho, não do modelo exato.")}</p>
    </div>
  </div>

  <Controls bind:this={panel} {device} {group} onsee={(g) => (seen = g)} watch={(d) => (draft = d)}>
    {#snippet top()}
      {#if device.kind === "keyboard" && device.layout}<div class="sec"><h2>{t("Teclado virtual")}</h2><VirtualKeyboard {device} {light} /></div>{/if}
    {/snippet}
    {#snippet extra()}
      {#if device.candidates.length}
        <div class="sec"><div class="q"><h2>{t("Qual é o seu modelo?")}</h2><p class="dim">{t("Estes modelos usam a mesma identificação USB. Confirme para liberar os ajustes certos.")}</p></div>
          <Menu label={t("Modelo")} value={device.identification === "user" || device.identification === "device" ? device.model : ""} options={[{ value: "", label: t("Não sei") }, ...device.candidates.map((c) => ({ value: c, label: c }))]} onselect={(v) => patch({ model: (v || null) as string })} /></div>
      {/if}
      {#if fixable}
        <div class="sec"><div class="q"><h2>{t("Este aparelho está certo?")}</h2><p class="dim">{t("Ele não está no catálogo, então o tipo foi deduzido do que o Windows informa. Corrija se estiver errado.")}</p></div>
          <div class="fix">
            <Menu label={t("Tipo")} value={device.kind} options={KINDS.map((k) => ({ value: k, label: t(KIND[k]) }))} onselect={(kind) => patch({ kind, model: null as unknown as string })} />
            {#if models.length}<Menu label={t("Modelo")} value={models.includes(named) ? named : ""} options={[{ value: "", label: t("Outro modelo") }, ...models.map((m) => ({ value: m, label: m }))]} onselect={(v) => patch({ kind: device.kind, model: (v || null) as string })} />{/if}
          </div></div>
      {/if}
      {#if device.groups.includes("audio")}<div class="sec link"><p>{t("Volume, silêncio e rotas deste aparelho ficam na página Áudio.")}</p><button class="btn" onclick={() => go({ name: "audio" })}>{t("Abrir Áudio")}</button></div>{/if}
      <div class="sec">
        <h2>{t("Sobre este aparelho")}</h2>
        <label class="nick"><span class="dim">{t("Apelido")}</span><input class="field" value={device.nickname ?? ""} placeholder={device.model} maxlength="40" onchange={(e) => patch({ nickname: e.currentTarget.value.trim() || null })} /></label>
        <dl>{#each facts as [k, v] (k)}<div><dt class="dim">{t(k)}</dt><dd class="num">{v}</dd></div>{/each}</dl>
        {#if device.driver.problem}<p class="bad">{t("Problema {n} no Gerenciador de Dispositivos", { n: device.driver.problem })}</p>{/if}
      </div>
    {/snippet}
  </Controls>
</section>

<style>
  section { display: grid; grid-template-columns: minmax(300px, 0.72fr) minmax(0, 1fr); gap: var(--gap); height: 100%; }
  section.wide { grid-template-columns: minmax(360px, 1.05fr) minmax(0, 1fr); }
  /* Sem moldura: a peça fica solta na luz da sala. */
  .show { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; gap: 10px; min-height: 0; min-width: 0; }
  .top { display: flex; align-items: center; gap: 14px; min-width: 0; }
  h1 { font-size: clamp(22px, 2.300vw, 46px); line-height: 1.06; font-stretch: 118%; }
  .foot { display: flex; align-items: center; justify-content: space-between; gap: 16px; flex-wrap: wrap; }
  .credit { width: 100%; font-size: 13px; }
  .sw { display: flex; gap: 9px; }
  .sw button { width: 22px; height: 22px; border-radius: 50%; box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.18); }
  .sw [aria-checked="true"] { outline: 2px solid var(--text); outline-offset: 2px; }
  .q { display: grid; gap: 4px; }
  .fix { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 10px; }
  .link { display: flex; align-items: center; justify-content: space-between; gap: 16px; }
  .nick { display: grid; grid-template-columns: 160px minmax(0, 340px); align-items: center; }
  dl { display: grid; gap: 10px; margin: 0; }
  dl div { display: grid; grid-template-columns: 160px minmax(0, 1fr); }
  dd { margin: 0; user-select: text; overflow-wrap: anywhere; }
  @container page (max-width: 912px) { section, section.wide { grid-template-columns: minmax(230px, 0.6fr) minmax(0, 1fr); } .nick, dl div { grid-template-columns: minmax(0, 1fr); gap: 4px; } .link { flex-wrap: wrap; } }
</style>
