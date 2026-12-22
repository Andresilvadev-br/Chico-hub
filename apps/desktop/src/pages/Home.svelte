<script lang="ts" module>
  /** Medida e rolagem da última visita: voltar encontra tudo onde estava, já no primeiro quadro. */
  const kept = { w: 1200, h: 800, top: 0 };
</script>

<script lang="ts">
  import { tick } from "svelte";
  import { lightOn } from "../lib/ambient.ts";
  import { t } from "../lib/i18n.svelte.ts";
  import { type Box, compose } from "../lib/layout.ts";
  import { D, follow, gsap, motion, play, rise } from "../lib/motion.svelte.ts";
  import { go } from "../lib/nav.ts";
  import { toneOf } from "../lib/photo.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import type { Device, Group } from "../lib/types.ts";
  import DeviceArt from "../ui/DeviceArt.svelte";
  import Icon, { type IconName } from "../ui/Icon.svelte";
  import Status from "../ui/Status.svelte";

  let w = $state(kept.w);
  let h = $state(kept.h);
  let list = $state(localStorage.getItem("home-list") === "1");
  const GAP = 16;
  const span = (d: Device) => (d.kind === "keyboard" && d.layout !== undefined ? 2 : 1);
  const plan = $derived.by(() => {
    const n = app.devices.length;
    if (list) return { boxes: app.devices.map((_, i): Box => ({ x: 0, y: i * 92, w, h: 82 })), height: n * 92 - 10 };
    return compose(app.devices.map(span), w, h, GAP);
  });

  const GROUPS: Record<Group, [IconName, string]> = {
    sensor: ["sensor", "Sensor"], buttons: ["buttons", "Botões"], power: ["power", "Energia"], memory: ["memory", "Memória"],
    microphone: ["microphone", "Microfone"], audio: ["speaker", "Áudio"], lighting: ["lighting", "Iluminação"], screen: ["screen", "Tela"],
  };
  const open = (d: Device, g?: Group) => go(g === "audio" ? { name: "audio" } : { name: "device", id: d.id, group: g });
  const profile = $derived(app.profiles.find((p) => p.id === app.activeProfile));
  const update = (d: Device) => app.software?.find((s) => s.update && s.devices.includes(d.model));

  function view(v: boolean) {
    if (v === list) return;
    list = v;
    localStorage.setItem("home-list", v ? "1" : "0");
  }

  /* As caixas são do GSAP: o Svelte nunca recria um bloco ao reorganizar, então nenhuma foto pisca. */
  const tiles = new Map<string, HTMLElement>();
  /** Cada bloco guarda o próprio deslocamento: cortá-lo inteiro evita animação que nunca começa e segura a tela na memória. */
  const moves = new Map<HTMLElement, gsap.core.Tween>();
  let shape = "";
  let entered = false;
  const place = (b: Box) => ({ x: b.x, y: b.y, width: b.w, height: b.h });
  $effect(() => {
    const boxes = plan.boxes, ids = app.devices.map((d) => d.id), key = `${list}|${ids.join()}`;
    const soft = entered && key !== shape && !motion.off;
    const flat = shape && list !== (shape.startsWith("true"));
    shape = key;
    ids.forEach((id, i) => {
      const el = tiles.get(id);
      if (!el) return;
      moves.get(el)?.kill();
      const fresh = !el.dataset.placed;
      el.dataset.placed = "1";
      if (!soft || fresh) gsap.set(el, place(boxes[i]!));
      else moves.set(el, gsap.to(el, { ...place(boxes[i]!), duration: 0.5, ease: "move", overwrite: false }));
      // Aparelho que acabou de chegar: a luz varre a peça e a imagem assenta.
      if (soft && fresh) show(el, id);
      if (soft && flat) gsap.fromTo(el.querySelectorAll(".pic, .id, .foot"), { opacity: 0 }, { opacity: 1, duration: 0.4, delay: 0.12, clearProps: "opacity" });
    });
  });
  function show(el: HTMLElement, id: string) {
    play(`new-${id}`, (tl) => tl
      .fromTo(el, { opacity: 0 }, { opacity: 1, duration: D.open }, 0.12)
      .fromTo(el.querySelector(".art"), { scale: 0.86, y: 16 }, { scale: 1, y: 0, duration: 0.6, ease: "pop", clearProps: "transform" }, 0.12)
      .fromTo(el.querySelector(".sweep"), { xPercent: -120, opacity: 1 }, { xPercent: 120, duration: 0.8, ease: "power2.inOut" }, 0.2)
      .set(el.querySelector(".sweep"), { opacity: 0 }));
  }
  // Reconexão e queda, no aparelho que continua na tela.
  let link: Record<string, boolean> = {};
  $effect(() => {
    const now = Object.fromEntries(app.devices.map((d) => [d.id, d.connected]));
    for (const [id, on] of Object.entries(now)) if (entered && on && link[id] === false && tiles.has(id)) show(tiles.get(id)!, id);
    link = now;
  });
  $effect(() => {
    if (app.intro || entered || !app.devices.length) return;
    void tick().then(() => {
      if (entered) return;
      entered = true;
      const els = app.devices.map((d) => tiles.get(d.id)).filter((x) => !!x);
      // Só opacidade no bloco: a posição já é dele. O deslocamento fica na foto.
      if (motion.off) return;
      play("home-in", (tl) => {
        const each = Math.min(0.06, 0.32 / els.length);
        tl.fromTo(els, { opacity: 0 }, { opacity: 1, duration: D.page, stagger: each, clearProps: "opacity" }, 0)
          .fromTo(els.map((e) => e.querySelector(".art")), { y: motion.px(30), scale: 0.95 }, { y: 0, scale: 1, duration: 0.7, stagger: each, clearProps: "transform" }, 0)
          .fromTo(els.map((e) => e.querySelector(".id")), { y: motion.px(12) }, { y: 0, duration: 0.5, stagger: each, clearProps: "transform" }, 0.05);
      });
    });
  });
  function tile(el: HTMLElement, id: string) {
    tiles.set(id, el);
    const f = follow(el);
    return { destroy() { f.destroy(); moves.get(el)?.kill(); moves.delete(el); if (tiles.get(id) === el) tiles.delete(id); } };
  }
  function gone(el: HTMLElement) {
    const d = motion.d(D.micro);
    gsap.to(el, { opacity: 0, duration: d });
    return { duration: d * 1000 };
  }
  function restore(el: HTMLElement) {
    queueMicrotask(() => (el.scrollTop = kept.top));
    el.addEventListener("scroll", () => (kept.top = el.scrollTop), { passive: true });
    const ro = new ResizeObserver(() => { kept.w = w = el.clientWidth; kept.h = h = el.clientHeight; });
    ro.observe(el);
    return { destroy: () => ro.disconnect() };
  }
  const wait = (el: HTMLElement) => rise(el.children, { y: 10 });
</script>

<section>
  <div class="bar">
    <h1 class="sr">{t("Início")}</h1>
    {#if app.scanned}<button class="btn quiet miss" onclick={() => go({ name: "diag", tab: "list" })}>{t("Falta algum aparelho?")}</button>{/if}
    <button class="btn icon quiet" class:on={list} aria-label={t("Ver em lista")} title={t("Ver em lista")} onclick={() => view(true)}><Icon name="list" size={22} /></button>
    <button class="btn icon quiet" class:on={!list} aria-label={t("Ver em blocos")} title={t("Ver em blocos")} onclick={() => view(false)}><Icon name="tiles" size={22} /></button>
  </div>

  <div class="scroll" use:restore>
    {#if !app.devices.length && !app.scanned}
      <div class="empty" use:wait><span class="radar"><i></i><i></i></span><p class="dim">{t("Procurando aparelhos")}</p></div>
    {:else if !app.devices.length}
      <div class="empty" use:wait><Icon name="usb" size={44} /><h2>{t("Nenhum aparelho detectado")}</h2><p class="dim">{t("Conecte um mouse, teclado, headset ou outro periférico. Ele aparece aqui sozinho.")}</p></div>
    {/if}
    <div class="stagebox" class:list style:height={`${plan.height}px`}>
      {#each app.devices as d (d.id)}
        {@const up = update(d)}
        <article class="tile" class:off={!d.connected} use:tile={d.id} out:gone|global onpointerenter={(e) => { if (motion.at("balanced")) lightOn(e.currentTarget, toneOf(d), 0.75); }}>
          <span class="glint" aria-hidden="true"><i class="sheen"></i><i class="sweep"></i></span>
          <button class="hit" aria-label={t("Abrir {d}", { d: title(d) })} onclick={() => open(d)}></button>
          <div class="id"><p class="dim">{d.vendor}</p><h2>{title(d)}</h2></div>
          <Status device={d} />
          <span class="pic" data-art={d.id}><span class="float"><DeviceArt kind={d.kind} finish={d.finish} layout={d.layout} vendor={d.vendor} model={d.model} /></span></span>
          <div class="foot">
            <p class="meta dim">
              {#if !d.connected}<span>{t("Desconectado")}</span>
              {:else}
                {#if profile}<span>{t("Perfil {p}", { p: profile.name })}</span>{/if}
                {#if up}<button class="new" onclick={() => go({ name: "drivers" })}>{t("Atualização disponível")}</button>{:else if app.software?.some((s) => s.installed && s.devices.includes(d.model))}<span>{t("Atualizado")}</span>{/if}
              {/if}
            </p>
            <span class="acts">
              {#each d.groups.slice(0, 3) as g (g)}
                <button class="btn icon" title={t(GROUPS[g][1])} aria-label={`${t(GROUPS[g][1])}: ${title(d)}`} onclick={() => open(d, g)}><Icon name={GROUPS[g][0]} /></button>
              {/each}
              {#if !d.groups.length}
                <button class="btn icon" title={t("Abrir {d}", { d: title(d) })} aria-label={t("Abrir {d}", { d: title(d) })} onclick={() => open(d)}><Icon name="edit" size={18} /></button>
              {/if}
            </span>
          </div>
        </article>
      {/each}
    </div>
  </div>
</section>

<style>
  section { display: grid; grid-template-rows: auto minmax(0, 1fr); height: 100%; }
  .bar { display: flex; justify-content: flex-end; gap: 4px; padding-bottom: 8px; }
  .bar .btn { color: var(--dim); }
  .bar .miss { margin-right: auto; }
  .bar .on { color: var(--text); }
  .scroll { overflow: hidden auto; min-height: 0; border-radius: var(--r); }
  .stagebox { position: relative; }
  .tile {
    position: absolute; left: 0; top: 0; container-type: size; border-radius: var(--r); overflow: hidden; background: var(--surface); box-shadow: var(--metal);
    display: grid; grid-template: "id st" auto "pic pic" minmax(0, 1fr) "foot foot" auto / minmax(0, 1fr) auto; gap: 6px 14px; padding: clamp(14px, 1.3vw, 26px);
  }
  /* Piso de estúdio: a peça pousa numa luz baixa, sem moldura em volta. */
  .tile::before { content: ""; position: absolute; inset: 26% -10% -30%; background: radial-gradient(50% 50% at 50% 46%, color-mix(in srgb, var(--tile-lit) 86%, transparent), transparent); pointer-events: none; }
  .glint { position: absolute; inset: 0; overflow: hidden; border-radius: inherit; pointer-events: none; }
  .sheen { position: absolute; left: -260px; top: -260px; width: 520px; height: 520px; border-radius: 50%; background: radial-gradient(closest-side, rgb(255 255 255 / 0.085), transparent); opacity: 0; transition: opacity 0.18s; }
  .tile:hover .sheen { opacity: 1; }
  .sweep { position: absolute; inset: 0; background: linear-gradient(105deg, transparent 35%, rgb(190 210 255 / 0.16) 50%, transparent 65%); opacity: 0; }
  .id { grid-area: id; min-width: 0; }
  .id p { font-size: 13px; font-weight: 540; }
  h2 { font-size: clamp(17px, 5.2cqw, 40px); line-height: 1.08; font-stretch: 116%; overflow-wrap: anywhere; }
  .hit { position: absolute; inset: 0; border-radius: inherit; z-index: 1; }
  .hit:hover { box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--text) 16%, transparent); }
  .hit:focus-visible { outline-offset: -3px; }
  .tile > :global(.status) { grid-area: st; align-self: start; min-height: 24px; }
  .tile > :global(.status), .id, .pic, .foot { position: relative; pointer-events: none; }
  .pic { grid-area: pic; min-height: 0; margin: 2px 0; perspective: 900px; transition: opacity 0.2s; }
  .float { display: block; width: 100%; height: 100%; }
  .off .pic { opacity: 0.32; }
  .foot { grid-area: foot; z-index: 2; display: flex; align-items: flex-end; justify-content: space-between; gap: 12px; min-height: 38px; }
  .meta { display: flex; flex-wrap: wrap; gap: 2px 14px; font-size: 13px; font-weight: 540; }
  .new { pointer-events: auto; color: var(--accent-text); font-size: 13px; font-weight: 580; }
  .new:hover { text-decoration: underline; }
  .acts { display: flex; gap: 8px; }
  .acts .btn { pointer-events: auto; background: color-mix(in srgb, var(--raised) 72%, transparent); }
  .acts .btn:hover { background: var(--accent); color: var(--on-accent); }
  @container (max-width: 300px) { .meta { display: none; } .foot { justify-content: flex-end; } }
  .list .tile { grid-template: "pic id st foot" minmax(0, 1fr) / 84px minmax(0, 1fr) auto minmax(150px, auto); align-items: center; gap: 20px; padding: 8px 18px 8px 14px; }
  .list .tile::before { display: none; }
  .list .pic { height: 66px; margin: 0; }
  .list h2 { font-size: 17px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .list .tile > :global(.status) { align-self: center; }
  .list .foot { align-items: center; justify-content: flex-end; }
  @container page (max-width: 812px) { .list .meta { display: none; } }
  .empty { height: 100%; color: var(--text); }
  .empty :global(svg) { color: var(--dim); }
  .radar { position: relative; width: 74px; height: 74px; border-radius: 50%; box-shadow: inset 0 0 0 1px var(--line); }
  .radar i { position: absolute; inset: 0; border-radius: 50%; border: 1.5px solid var(--accent-text); animation: radar 1.8s var(--ease) infinite; }
  .radar i + i { animation-delay: 0.9s; }
  @keyframes radar { from { transform: scale(0.1); opacity: 1; } to { transform: scale(1); opacity: 0; } }
</style>
