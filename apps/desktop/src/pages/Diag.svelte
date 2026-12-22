<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { KEYS } from "../lib/keys.ts";
  import { loop, pill, rise } from "../lib/motion.svelte.ts";
  import { app, text, title } from "../lib/state.svelte.ts";
  import type { DiagEvent } from "../lib/types.ts";
  import Icon from "../ui/Icon.svelte";
  import Seen from "../ui/Seen.svelte";

  type Tab = "mouse" | "keyboard" | "pad" | "sound" | "list";
  const TABS: [Tab, string][] = [["mouse", "Mouse"], ["keyboard", "Teclado"], ["pad", "Controle"], ["sound", "Som"], ["list", "Aparelhos"]];
  let tab = $state<Tab>(app.page.name === "diag" && app.page.tab ? app.page.tab : "mouse");
  let moving = $state<string | null>(null);
  let error = $state("");

  type Rate = Extract<DiagEvent, { type: "rate" }>;
  let rate = $state<Rate | null>(null);
  let from = $state<string | null>(null);
  let down = $state<Record<string, boolean>>({});
  let clicks = $state<Record<string, number>>({});
  let doubles = $state<{ button: string; ms: number }[]>([]);
  let wheel = $state(0);
  let keys = $state<Record<number, "down" | "seen">>({});
  const BUTTONS = [["left", "Esquerdo"], ["middle", "Do meio"], ["right", "Direito"], ["back", "Voltar"], ["forward", "Avançar"]] as const;
  const NOMINAL = [125, 250, 500, 1000, 2000, 4000, 8000];
  const nominal = (hz: number) => NOMINAL.reduce((a, b) => (Math.abs(Math.log(b / hz)) < Math.abs(Math.log(a / hz)) ? b : a));
  const who = $derived(app.devices.find((d) => d.id === from));
  const tested = $derived(Object.keys(keys).length);
  const held = $derived(Object.values(keys).filter((k) => k === "down").length);
  let most = $state(0);

  function clear() {
    rate = null; from = null; clicks = {}; doubles = []; wheel = 0; keys = {}; most = 0;
  }
  function take(e: DiagEvent) {
    if (tab === "list") { if (e.type !== "key" && e.usb) moving = e.usb; return; }
    if (e.type === "key") {
      if (tab !== "keyboard") return;
      from = e.device;
      keys[e.scan] = e.down ? "down" : "seen";
      most = Math.max(most, Object.values(keys).filter((k) => k === "down").length);
    } else if (tab === "mouse") {
      if (e.type === "rate") { rate = e; from = e.device; }
      else if (e.type === "button") { down[e.button] = e.down; if (e.down) clicks[e.button] = (clicks[e.button] ?? 0) + 1; }
      else if (e.type === "double_click") doubles = [{ button: e.button, ms: e.ms }, ...doubles].slice(0, 4);
      else wheel += Math.sign(e.delta);
    }
  }

  let pads = $state<{ index: number; id: string; buttons: number[]; axes: number[] }[]>([]);
  onMount(() => {
    const off = app.api.on("diag", take);
    void app.api.call("diag.input", { on: true }).catch((e) => (error = t(text(e))));
    // Durante o teste as teclas não acionam a interface (Tab, espaço, F5).
    const block = (e: KeyboardEvent) => { if (tab === "keyboard" && !e.ctrlKey) e.preventDefault(); };
    window.addEventListener("keydown", block, true);
    return () => { off(); window.removeEventListener("keydown", block, true); void app.api.call("diag.input", { on: false }).catch(() => {}); void ctx?.close(); };
  });

  // O navegador não avisa quando um analógico se move: só há leitura por quadro com esta aba aberta.
  $effect(() => {
    if (tab !== "pad") return;
    return loop(() => {
      const now = navigator.getGamepads().filter((g) => !!g).map((g) => ({ index: g.index, id: g.id, buttons: g.buttons.map((b) => b.value), axes: [...g.axes] }));
      if (JSON.stringify(now) !== JSON.stringify(pads)) pads = now;
    });
  });
  let first = true;
  const enter = (el: HTMLElement) => { if (!first) rise(el.querySelectorAll(".card, .empty"), { y: 12, d: 0.28 }); first = false; };

  let ctx: AudioContext | undefined;
  let playing = $state("");
  function tone(side: "left" | "right" | "both") {
    ctx ??= new AudioContext();
    const o = new OscillatorNode(ctx, { frequency: 440 });
    const g = new GainNode(ctx, { gain: 0 });
    const p = new StereoPannerNode(ctx, { pan: side === "left" ? -1 : side === "right" ? 1 : 0 });
    o.connect(g).connect(p).connect(ctx.destination);
    const n = ctx.currentTime;
    g.gain.setTargetAtTime(0.18, n, 0.02);
    g.gain.setTargetAtTime(0, n + 0.8, 0.04);
    o.start(n);
    o.stop(n + 1.1);
    playing = side;
    o.onended = () => { if (playing === side) playing = ""; };
  }
  const output = $derived(app.audio.outputs.find((o) => o.isDefault));
</script>

<section class="page">
  <header><h1>{t("Diagnóstico")}</h1>
    <div class="seg" role="tablist" use:pill={() => tab}>{#each TABS as [k, l] (k)}<button role="tab" aria-selected={tab === k} aria-checked={tab === k} onclick={() => { tab = k; clear(); }}>{t(l)}</button>{/each}</div>
    {#if tab === "mouse" || tab === "keyboard"}<button class="btn quiet" onclick={clear}>{t("Recomeçar")}</button>{/if}
  </header>
  {#key tab}<div class="scroll" use:enter>
    {#if error}<div class="empty"><h2>{error}</h2></div>
    {:else if tab === "mouse"}
      <div class="two">
        <article class="card rate">
          <h2>{t("Taxa de resposta")}</h2>
          {#if rate}<p class="big num">{rate.hz}<small> Hz</small></p>{:else}<p class="idle">{t("Aguardando movimento")}</p>{/if}
          <p class="dim">{rate ? `${who ? title(who) : t("Mouse")}. ${t("Mais próxima de {n} Hz", { n: nominal(rate.average) })}` : t("Mova o mouse em círculos rápidos, sem parar, por alguns segundos.")}</p>
          <dl class="num"><div><dt>{t("Média")}</dt><dd>{rate ? `${rate.average} Hz` : "–"}</dd></div><div><dt>{t("Maior valor")}</dt><dd>{rate ? `${rate.peak} Hz` : "–"}</dd></div><div><dt>{t("Variação entre envios")}</dt><dd>{rate ? `${rate.jitter_us} µs` : "–"}</dd></div></dl>
        </article>
        <article class="card">
          <h2>{t("Botões e roda")}</h2>
          <ul class="btns">{#each BUTTONS as [b, l] (b)}<li class:down={down[b]} class:seen={clicks[b]}><span>{t(l)}</span><strong class="num">{clicks[b] ?? 0}</strong></li>{/each}
            <li class:seen={wheel !== 0}><span>{t("Roda")}</span><strong class="num">{wheel > 0 ? `+${wheel}` : wheel}</strong></li></ul>
          {#if doubles.length}<p class="warn">{t("Clique duplo sem querer: {b}, {n} ms entre os dois. O contato do botão pode estar gasto.", { b: t(BUTTONS.find((x) => x[0] === doubles[0]!.button)?.[1] ?? "").toLowerCase(), n: doubles[0]!.ms.toFixed(0) })}</p>
          {:else}<p class="dim">{t("Clique devagar, uma vez por vez. Se um clique contar dois em menos de 40 ms, aparece um aviso aqui.")}</p>{/if}
        </article>
      </div>
    {:else if tab === "list"}<Seen {moving} />
    {:else if tab === "keyboard"}
      <article class="card kb">
        <div class="board">
          {#each [KEYS.main, KEYS.nav, KEYS.pad] as part, i (i)}
            <div class="part" style:flex={[15, 3, 4][i]}>{#each part as row, r (r)}<div class="krow">{#each row as k, j (j)}{#if k}<span class="key {keys[k[1]] ?? ''}" style:flex={k[2] ?? 1}>{k[0]}</span>{:else}<span class="gap"></span>{/if}{/each}</div>{/each}</div>
          {/each}
        </div>
        <p class="dim">{t("Aperte cada tecla. As que já responderam ficam marcadas. Nada do que você digita é guardado.")}</p>
        <dl class="num"><div><dt>{t("Teclas testadas")}</dt><dd>{tested}</dd></div><div><dt>{t("Apertadas agora")}</dt><dd>{held}</dd></div><div><dt>{t("Máximo ao mesmo tempo")}</dt><dd>{most}</dd></div></dl>
      </article>
    {:else if tab === "pad"}
      {#each pads as g (g.index)}
        <article class="card pad"><h2>{g.id.replace(/\s*\(.*\)$/, "")}</h2>
          <div class="sticks">{#each Array.from({ length: Math.floor(g.axes.length / 2) }) as _, i (i)}<div class="stick"><i style:left={`${50 + g.axes[i * 2]! * 42}%`} style:top={`${50 + g.axes[i * 2 + 1]! * 42}%`}></i><span class="num dim">{g.axes[i * 2]!.toFixed(2)}, {g.axes[i * 2 + 1]!.toFixed(2)}</span></div>{/each}</div>
          <ul class="btns">{#each g.buttons as b, i (i)}<li class:down={b > 0.05}><span>{i + 1}</span><strong class="num">{Math.round(b * 100)}%</strong></li>{/each}</ul>
          <p class="dim">{t("Solte os analógicos: valores longe de 0,00 em repouso indicam desgaste.")}</p>
        </article>
      {:else}<div class="empty"><h2>{t("Nenhum controle respondendo")}</h2><p class="dim">{t("Conecte o controle e aperte qualquer botão.")}</p></div>{/each}
    {:else}
      <article class="card sound"><h2>{t("Canais do som")}</h2>
        <p class="dim">{output ? t("O tom toca em {o}, a saída padrão, no volume atual.", { o: output.name }) : t("Nenhuma saída de áudio ativa.")}</p>
        <div class="tones">{#each [["left", "Esquerdo"], ["both", "Os dois lados"], ["right", "Direito"]] as const as [k, l] (k)}<button class="btn" class:primary={playing === k} disabled={!output} onclick={() => tone(k)}><Icon name="speaker" size={18} />{t(l)}</button>{/each}</div>
      </article>
    {/if}
  </div>{/key}
</section>

<style>
  .two { display: grid; grid-template-columns: repeat(auto-fit, minmax(380px, 1fr)); gap: var(--gap); }
  .card { display: grid; gap: 16px; align-content: start; }
  .big { font-size: clamp(56px, 6vw, 104px); font-stretch: 112%; font-weight: 700; line-height: 1; letter-spacing: -0.02em; }
  .big small { font-size: 0.32em; color: var(--dim); font-weight: 560; letter-spacing: 0; }
  .idle { font-size: 26px; font-stretch: 112%; font-weight: 680; color: var(--dim); min-height: clamp(56px, 6vw, 104px); display: grid; align-items: center; }
  dl { display: flex; flex-wrap: wrap; gap: 14px 40px; margin: 0; }
  dt { color: var(--dim); font-size: 14px; }
  dd { margin: 0; font-size: 20px; font-weight: 640; }
  .btns { display: grid; grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); gap: 8px; }
  .btns li { display: flex; justify-content: space-between; align-items: center; height: 46px; padding: 0 14px; border-radius: 10px; border: 1px solid var(--line); }
  .btns .seen { border-color: var(--good); }
  .btns .down { background: var(--accent); border-color: transparent; color: var(--on-accent); }
  .board { display: flex; gap: clamp(8px, 1vw, 18px); max-width: 1500px; font-size: clamp(9px, 0.8vw, 14px); }
  .part { display: grid; gap: clamp(3px, 0.35vw, 6px); min-width: 0; }
  .krow { display: flex; gap: clamp(3px, 0.35vw, 6px); height: clamp(30px, 3.4vw, 56px); }
  .part:not(:first-child) .krow { min-height: 1px; }
  .key, .gap { flex: 1; min-width: 0; }
  .key { display: grid; place-items: center; overflow: hidden; border-radius: 7px; background: var(--raised); border: 1px solid var(--line); font-weight: 560; }
  .key.seen { border-color: var(--good); color: var(--good); }
  .key.down { background: var(--accent); border-color: transparent; color: var(--on-accent); }
  .sticks { display: flex; gap: 30px; }
  .stick { position: relative; width: 150px; height: 150px; border-radius: 50%; border: 1px solid var(--line); background: var(--raised); margin-bottom: 26px; }
  .stick i { position: absolute; width: 18px; height: 18px; margin: -9px; border-radius: 50%; background: var(--accent); }
  .stick span { position: absolute; top: calc(100% + 6px); left: 0; right: 0; text-align: center; font-size: 13px; }
  .tones { display: flex; gap: 10px; flex-wrap: wrap; }
  @container page (max-width: 912px) { .two { grid-template-columns: minmax(0, 1fr); } }
  @container page (max-width: 772px) { .kb { overflow-x: auto; } .board { width: 780px; font-size: 10px; } }
</style>
