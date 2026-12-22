<script lang="ts">
  import { onMount, tick } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { D, draw, gsap, motion, play, stop } from "../lib/motion.svelte.ts";
  import { app } from "../lib/state.svelte.ts";
  import type { Levels, Send, Source } from "../lib/types.ts";
  import Analyzer from "../ui/Analyzer.svelte";
  import AppIcon from "../ui/AppIcon.svelte";
  import DeviceArt from "../ui/DeviceArt.svelte";
  import Icon from "../ui/Icon.svelte";
  import Menu from "../ui/Menu.svelte";
  import Meter from "../ui/Meter.svelte";
  import Slider from "../ui/Slider.svelte";

  const WIRES = ["#4c86ff", "#ffa04d", "#a586ff", "#43cc94", "#ff79ae", "#4fd0e6"];
  const a = $derived(app.audio);
  const color = (out: string) => WIRES[Math.max(0, a.outputs.findIndex((o) => o.id === out)) % WIRES.length]!;
  const outName = (id: string) => a.outputs.find((o) => o.id === id)?.name ?? id;
  const save = () => app.audioChanged();

  let open = $state<Record<string, boolean>>({});
  let board: HTMLElement;
  let high = $state(innerHeight);
  /** Janela baixa guarda o espaço para o mixer. */
  const tall = $derived(high >= 640);
  let svg: SVGSVGElement;
  let drag = $state<{ key: string; x: number; y: number; over: string | null } | null>(null);

  /* Medidores e fios são atualizados direto no DOM: nenhum componente é redesenhado a cada quadro. */
  const meters = new Map<string, HTMLElement>();
  function register(id: string, el: HTMLElement) {
    meters.set(id, el);
    return () => { if (meters.get(id) === el) meters.delete(id); };
  }
  // −60 dB a 0 dB ocupam o medidor inteiro.
  const db = (v: number) => (v <= 0.001 ? 0 : 1 + Math.log10(v) / 3);
  function levels(l: Levels) {
    for (const [id, el] of meters) {
      const v = l[id] ?? [0, 0];
      (el.children[0] as HTMLElement).style.setProperty("--l", db(v[0]).toFixed(3));
      (el.children[1] as HTMLElement).style.setProperty("--l", db(v[1]).toFixed(3));
    }
    for (const p of svg?.querySelectorAll<SVGPathElement>("path.glow") ?? []) {
      const v = l[p.dataset.src!] ?? [0, 0];
      p.style.opacity = p.dataset.off ? "0" : String((Math.max(v[0], v[1]) * 0.5).toFixed(2));
    }
  }

  type Wire = { key: string; src: string; d: string; c: string; off: boolean };
  let wires = $state<Wire[]>([]);
  let size = $state({ w: 0, h: 0 });
  const curve = (x1: number, y1: number, x2: number, y2: number) => {
    const k = Math.max(40, (x2 - x1) * 0.5);
    return `M${x1} ${y1}C${x1 + k} ${y1} ${x2 - k} ${y2} ${x2} ${y2}`;
  };
  function measure() {
    if (!board) return;
    const b = board.getBoundingClientRect();
    const at = (el: Element) => { const r = el.getBoundingClientRect(); return [r.left + r.width / 2 - b.left, r.top + r.height / 2 - b.top] as const; };
    size = { w: b.width, h: b.height };
    const into: Record<string, number> = {};
    wires = a.sources.flatMap((s) => s.sends.flatMap((n) => {
      const key = `${s.id}>${n.output}`;
      const p = board.querySelector(`[data-port="${CSS.escape(key)}"]`) ?? board.querySelector(`[data-port="${CSS.escape(s.id)}"]`);
      const o = board.querySelector(`[data-in="${CSS.escape(n.output)}"]`);
      if (!p || !o) return [];
      const [x1, y1] = at(p), [x2, y2] = at(o);
      into[n.output] = (into[n.output] ?? 0) + 1;
      return [{ key, src: s.id, d: curve(x1, y1, x2, y2), c: color(n.output), off: s.muted || n.muted || !!a.outputs.find((z) => z.id === n.output)?.muted }];
    }));
  }
  $effect(() => {
    void JSON.stringify([a, open]);
    measure();
  });

  // Janela minimizada: o Rust para de medir o som.
  $effect(() => { if (!motion.asleep) return app.api.onLevels(levels); });
  onMount(() => {
    const ro = new ResizeObserver(measure);
    ro.observe(board);
    for (const el of board.children) ro.observe(el);
    // Programas que começam ou param de tocar não geram aviso do Windows.
    const again = setInterval(() => { if (!motion.asleep && !drag && !board.contains(document.activeElement?.closest("input[type=range]:active") ?? null)) void app.loadAudio(); }, 3000);
    void app.loadAudio();
    // Os cartões entram dos lados; os cabos só são medidos e ligados quando tudo parou.
    if (!motion.off) {
      gsap.set(svg, { opacity: 0 });
      play("audio-in", (tl) => tl
        .fromTo(board.querySelectorAll(".strip"), { opacity: 0, x: motion.px(-26) }, { opacity: 1, x: 0, duration: D.page, stagger: 0.035, clearProps: "transform,opacity" }, 0)
        .fromTo(board.querySelectorAll(".out"), { opacity: 0, x: motion.px(26) }, { opacity: 1, x: 0, duration: D.page, stagger: 0.05, clearProps: "transform,opacity" }, 0.04), 0, () => {
        measure();
        void tick().then(() => { gsap.set(svg, { opacity: 1 }); draw(svg.querySelectorAll(".wire"), { d: 0.6 }); });
      });
    }
    return () => { stop("audio-in"); ro.disconnect(); clearInterval(again); };
  });

  function route(s: Source, n: Send, to: string) {
    if (n.output === to) return;
    // Já havia envio para essa saída: o arraste funde os dois.
    const i = s.sends.findIndex((x) => x.output === to);
    if (i >= 0) s.sends.splice(i, 1);
    n.output = to;
    save();
  }
  function grab(e: PointerEvent, s: Source, n: Send) {
    const el = e.currentTarget as HTMLElement;
    e.preventDefault();
    el.setPointerCapture(e.pointerId);
    const move = (ev: PointerEvent) => {
      const b = board.getBoundingClientRect();
      const hit = document.elementsFromPoint(ev.clientX, ev.clientY).map((x) => x.closest<HTMLElement>("[data-out]")?.dataset.out).find(Boolean);
      drag = { key: `${s.id}>${n.output}`, x: ev.clientX - b.left, y: ev.clientY - b.top, over: hit ?? null };
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("lostpointercapture", () => {
      el.removeEventListener("pointermove", move);
      const to = drag?.over;
      drag = null;
      if (to) route(s, n, to);
    }, { once: true });
  }
  const dragWire = $derived.by(() => {
    if (!drag) return "";
    const p = wires.find((w) => w.key === drag!.key)?.d.match(/^M([\d.-]+) ([\d.-]+)/);
    return p ? curve(+p[1]!, +p[2]!, drag.x, drag.y) : "";
  });
  const free = (s: Source) => a.outputs.filter((o) => !s.sends.some((n) => n.output === o.id));
  function addSend(s: Source) {
    s.sends.push({ output: free(s)[0]!.id, volume: 70, muted: false });
    open[s.id] = true;
    save();
  }
  const setDefault = (id: string) => { for (const o of a.outputs) o.isDefault = o.id === id; save(); };
  const sections = [["input", "Entradas"], ["app", "Aplicativos"]] as const;
</script>

{#snippet mute(on: boolean, name: string, f: () => void, mic = false)}
  <button class="btn icon mute" class:cut={on} aria-label={t(on ? "Ativar som de {d}" : "Silenciar {d}", { d: name })} title={t(on ? "Ativar som de {d}" : "Silenciar {d}", { d: name })} onclick={f}>
    <Icon name={mic ? (on ? "micoff" : "microphone") : on ? "muted" : "speaker"} size={18} />
  </button>
{/snippet}

{#snippet port(s: Source, n: Send)}
  <button class="port" data-port={`${s.id}>${n.output}`} style:--c={color(n.output)} title={t("Arraste até uma saída para mudar a rota")} tabindex="-1" aria-hidden="true" onpointerdown={(e) => grab(e, s, n)}></button>
{/snippet}

<svelte:window bind:innerHeight={high} />
<section>
  <h1>{t("Áudio")}</h1>
  <div class="scroll">
    {#if app.audioError}<div class="empty"><h2>{t("O Windows não informou o áudio")}</h2><p class="dim">{app.audioError}</p><button class="btn" onclick={() => app.loadAudio()}>{t("Tentar de novo")}</button></div>
    {:else if !a.outputs.length && !a.sources.length}<div class="empty"><h2>{t("Nenhum dispositivo de áudio ativo")}</h2><p class="dim">{t("Conecte um fone, caixa de som ou microfone.")}</p></div>{/if}
    {#if tall && a.outputs.length}<Analyzer output={a.outputs.find((o) => o.isDefault)?.name ?? ""} />{/if}
    <div class="board" class:gone={!a.outputs.length && !a.sources.length} bind:this={board}>
      <svg bind:this={svg} width={size.w} height={size.h} aria-hidden="true">
        {#each wires as w (w.key)}
          <path class="glow" data-src={w.src} data-off={w.off ? "1" : undefined} d={w.d} stroke={w.c} />
          <path class="wire" class:off={w.off} class:ghost={drag?.key === w.key} d={w.d} stroke={w.c} />
        {/each}
        {#if drag}<path class="wire" d={dragWire} stroke={color(drag.over ?? drag.key.split(">")[1]!)} />{/if}
      </svg>

      <div class="left">
        {#each sections.filter(([k]) => a.sources.some((s) => s.kind === k)) as [kind, label] (kind)}
          <h2>{t(label)}</h2>
          {#each a.sources.filter((s) => s.kind === kind) as s (s.id)}
            {@const exp = !!open[s.id]}
            <article class="strip" class:exp class:cut={s.muted}>
              <div class="head">
                {#if kind === "input"}<span class="badge" style:--c="var(--text)"><Icon name="microphone" size={18} /></span>{:else}<AppIcon id={s.id} name={s.name} color={s.color} />{/if}
                <div class="who"><h3>{s.name}</h3><Meter id={s.id} {register} /></div>
                {@render mute(s.muted, s.name, () => { s.muted = !s.muted; save(); }, kind === "input")}
                <button class="btn icon quiet chev" aria-expanded={exp} aria-label={t(exp ? "Ocultar envios de {d}" : "Mostrar envios de {d}", { d: s.name })} onclick={() => (open[s.id] = !exp)}><Icon name="chevron" /></button>
              </div>
              {#if !exp}
                <div class="ports">{#each s.sends as n (n.output)}{@render port(s, n)}{/each}</div>
              {:else}
                {#if kind === "input"}
                  <div class="send"><span class="to dim">{t("Nível de entrada")}</span><Slider label={t("Nível de entrada")} bind:value={s.gain} color="var(--text)" oninput={save} /></div>
                {/if}
                {#each s.sends as n, i (n)}
                  <div class="send" class:mut={n.muted}>
                    <div class="to">
                      <Menu small label={t("Saída de {d}", { d: s.name })} value={n.output} options={a.outputs.map((o) => ({ value: o.id, label: o.name }))} onselect={(v) => route(s, n, v)} />
                      {#if i > 0 || kind === "input"}<button class="x" aria-label={`${t("Remover envio")}: ${outName(n.output)}`} title={t("Remover envio")} onclick={() => { s.sends.splice(i, 1); save(); }}><Icon name="close" size={14} /></button>{/if}
                    </div>
                    <Slider label={t("Volume de {d}", { d: `${s.name}, ${outName(n.output)}` })} bind:value={n.volume} color={color(n.output)} oninput={save} />
                    {@render mute(n.muted, `${s.name}, ${outName(n.output)}`, () => { n.muted = !n.muted; save(); })}
                    {@render port(s, n)}
                  </div>
                {/each}
                {#if !s.sends.length}<p class="dim none">{t("Não enviado a nenhuma saída")}</p>{/if}
                {#if free(s).length}<button class="btn quiet more" onclick={() => addSend(s)}><Icon name="plus" size={18} />{t("Enviar também para outra saída")}</button>{/if}
              {/if}
            </article>
          {/each}
        {/each}
      </div>

      <div class="right">
        <h2>{t("Saídas")}</h2>
        {#each a.outputs as o (o.id)}
          <article class="out" class:over={drag?.over === o.id} class:cut={o.muted} data-out={o.id} style:--c={color(o.id)}>
            <span class="in" data-in={o.id}></span>
            <span class="pic"><DeviceArt kind={o.kind} finish={o.finish} vendor={o.vendor} model={o.model} /></span>
            <div class="info">
              <div class="row title"><h3>{o.name}</h3>
                {#if o.isDefault}<span class="def">{t("Saída padrão")}</span>{:else}<button class="def set" onclick={() => setDefault(o.id)}>{t("Tornar padrão")}</button>{/if}
              </div>
              <p class="dim num">{o.format}</p>
              <Meter id={o.id} {register} />
              <div class="row"><Slider label={t("Volume de {d}", { d: o.name })} bind:value={o.volume} color={color(o.id)} oninput={save} />{@render mute(o.muted, o.name, () => { o.muted = !o.muted; save(); })}</div>
            </div>
          </article>
        {/each}
      </div>
    </div>
  </div>
</section>

<style>
  section { display: grid; grid-template-rows: auto minmax(0, 1fr); height: 100%; }
  h1 { font-size: clamp(24px, 2vw, 38px); line-height: 1.15; padding-bottom: 10px; }
  h2 { font-size: 14px; font-stretch: 100%; font-weight: 580; letter-spacing: 0; color: var(--dim); margin: 6px 0 -2px; }
  h2:not(:first-child) { margin-top: 14px; }
  h3 { font-size: 17px; line-height: 1.25; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; min-width: 0; }
  .scroll { overflow: hidden auto; min-height: 0; scrollbar-gutter: stable; display: grid; align-content: start; gap: 12px; border-radius: var(--r); }
  .board { position: relative; display: grid; grid-template-columns: minmax(360px, 1fr) clamp(90px, 15vw, 420px) minmax(340px, 1.050fr); align-items: start; }
  .gone { display: none; }
  svg { position: absolute; inset: 0; pointer-events: none; z-index: 1; }
  path { fill: none; stroke-linecap: round; }
  .wire { stroke-width: 2.500; transition: stroke-opacity 0.2s; }
  .wire.off { stroke-opacity: 0.35; stroke-dasharray: 2 8; }
  .wire.ghost { stroke-opacity: 0.18; }
  .glow { stroke-width: 9; opacity: 0; transition: opacity 0.12s linear; }
  .left { grid-column: 1; display: grid; gap: 10px; }
  .right { grid-column: 3; display: grid; gap: 10px; position: sticky; top: 0; }

  .strip { position: relative; border-radius: var(--r); background: var(--surface); box-shadow: var(--metal); padding: 14px 22px 14px 14px; }
  .strip.exp { box-shadow: var(--metal), var(--shadow); }
  .head { display: flex; align-items: center; gap: 12px; }
  .who { flex: 1; min-width: 0; display: grid; gap: 9px; }
  .mute { box-shadow: none; background: none; color: var(--dim); }
  .mute:hover { color: var(--text); }
  .mute.cut { color: var(--bad); }
  .cut :global(.badge), .cut h3, .cut .pic, .mut :global(.slider) { opacity: 0.5; }
  .chev { margin: 0 -4px 0 -8px; color: var(--dim); }
  .chev :global(svg) { transition: transform 0.2s; }
  .exp .chev :global(svg) { transform: rotate(180deg); }
  .port { width: 16px; height: 16px; border-radius: 50%; background: var(--c); border: 3px solid var(--bg); cursor: grab; position: absolute; right: -8px; z-index: 2; touch-action: none; transition: transform 0.15s; }
  .port::before { content: ""; position: absolute; inset: -9px; }
  .port:hover { transform: scale(1.350); }
  .ports { position: absolute; right: 0; top: 0; bottom: 0; display: grid; align-content: center; gap: 4px; width: 0; }
  .ports .port { position: relative; right: 8px; }
  .send { position: relative; display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; column-gap: 8px; padding: 12px 0 2px 54px; }
  .send .to { grid-column: 1 / -1; display: flex; align-items: center; gap: 6px; min-height: 28px; font-size: 14px; }
  .send .port { right: -30px; bottom: 13px; }
  .send > :global(.slider:last-child) { grid-column: 1 / -1; }
  .x { display: grid; place-items: center; width: 28px; height: 28px; border-radius: 7px; color: var(--dim); }
  .x:hover { color: var(--text); }
  .more { margin: 8px 0 0 42px; padding: 0 12px; font-size: 14px; color: var(--dim); }
  .more:hover { color: var(--text); }
  .none { padding: 12px 0 0 54px; }

  .out { position: relative; display: grid; grid-template-columns: clamp(96px, 10vw, 190px) minmax(0, 1fr); align-items: center; gap: clamp(12px, 1.500vw, 26px); min-height: clamp(150px, 21vh, 250px); padding: 16px 16px 16px 24px; border-radius: var(--r); background: radial-gradient(42% 75% at 20% 50%, color-mix(in srgb, var(--tile-lit) 80%, transparent), transparent), var(--surface); box-shadow: var(--metal); transition: box-shadow 0.15s; }
  .out.over { box-shadow: 0 0 0 2px var(--c), 0 0 34px -4px var(--c); }
  .in { position: absolute; left: -6px; top: 50%; width: 12px; height: 12px; margin-top: -6px; border-radius: 50%; background: var(--c); z-index: 2; }
  .pic { height: clamp(100px, 16vh, 200px); }
  .info { display: grid; gap: 8px; min-width: 0; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 10px; min-width: 0; }
  .title { flex-wrap: wrap; gap: 0 10px; }
  .info p { font-size: 14px; margin-top: -8px; }
  .def { flex: none; font-size: 13px; font-weight: 560; color: var(--dim); }
  .set { color: var(--accent-text); padding: 4px 0; }
  .set:hover { text-decoration: underline; }
  @container page (max-width: 1060px) { .board { grid-template-columns: minmax(330px, 1fr) 70px minmax(300px, 1fr); } }
  /* Sem largura para os fios: as saídas descem e cada envio é escolhido no menu do cartão. */
  @container page (max-width: 812px) {
    .board { grid-template-columns: minmax(0, 1fr); gap: 18px; }
    .right { grid-column: 1; position: static; }
    svg, .port, .ports, .in { display: none; }
  }
</style>
