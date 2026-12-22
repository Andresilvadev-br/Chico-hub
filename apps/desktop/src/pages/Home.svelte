<script lang="ts">
  import { animate, stagger } from "@ultra-motion-x/web";
  import { onMount } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { rows } from "../lib/layout.ts";
  import { go } from "../lib/nav.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import type { Device, Group } from "../lib/types.ts";
  import DeviceArt from "../ui/DeviceArt.svelte";
  import Icon, { type IconName } from "../ui/Icon.svelte";
  import Status from "../ui/Status.svelte";

  let w = $state(1200);
  let h = $state(800);
  let list = $state(localStorage.getItem("home-list") === "1");
  let root: HTMLElement;

  const span = (d: Device) => (d.kind === "keyboard" && d.layout !== undefined ? 2 : 1);
  const layout = $derived(rows(app.devices, span, w));
  const rowH = $derived(Math.max(250, Math.min(560, (h - (layout.length - 1) * 20) / Math.max(1, layout.length))));

  const GROUPS: Record<Group, [IconName, string]> = {
    sensor: ["sensor", "Sensor"], buttons: ["buttons", "Botões"], power: ["power", "Energia"], memory: ["memory", "Memória"],
    microphone: ["microphone", "Microfone"], audio: ["speaker", "Áudio"], lighting: ["lighting", "Iluminação"], screen: ["screen", "Tela"],
  };
  const open = (d: Device, g?: Group) => go(g === "audio" ? { name: "audio" } : { name: "device", id: d.id, group: g });

  function view(v: boolean) {
    list = v;
    localStorage.setItem("home-list", v ? "1" : "0");
  }
  let first = true;
  onMount(() => {
    if (first) animate([...root.querySelectorAll(".tile")], { opacity: [0, 1], y: [18, 0] }, { spring: "standard", stagger: stagger(35) });
    first = false;
  });
</script>

{#snippet actions(d: Device)}
  <span class="acts">
    {#each d.groups.slice(0, 3) as g (g)}
      <button class="btn icon" title={t(GROUPS[g][1])} aria-label={`${t(GROUPS[g][1])}: ${title(d)}`} onclick={() => open(d, g)}><Icon name={GROUPS[g][0]} /></button>
    {/each}
    {#if !d.groups.length}
      <button class="btn icon" title={t("Abrir {d}", { d: title(d) })} aria-label={t("Abrir {d}", { d: title(d) })} onclick={() => open(d)}><Icon name="edit" size={18} /></button>
    {/if}
  </span>
{/snippet}

<section bind:this={root}>
  <div class="bar">
    <h1 class="sr">{t("Início")}</h1>
    <button class="btn icon quiet" class:on={list} aria-pressed={undefined} aria-label={t("Ver em lista")} title={t("Ver em lista")} onclick={() => view(true)}><Icon name="list" size={22} /></button>
    <button class="btn icon quiet" class:on={!list} aria-label={t("Ver em blocos")} title={t("Ver em blocos")} onclick={() => view(false)}><Icon name="tiles" size={22} /></button>
  </div>

  <div class="scroll" bind:clientWidth={w} bind:clientHeight={h}>
    {#if !app.devices.length && !app.scanned}
      <div class="empty"><span class="spin"></span><p class="dim">{t("Procurando aparelhos")}</p></div>
    {:else if !app.devices.length}
      <div class="empty"><h2>{t("Nenhum aparelho detectado")}</h2><p class="dim">{t("Conecte um mouse, teclado, headset ou outro periférico. Ele aparece aqui sozinho.")}</p></div>
    {:else if list}
      <ul class="list">
        {#each app.devices as d (d.id)}
          <li class="tile">
            <button class="hit" aria-label={t("Abrir {d}", { d: title(d) })} onclick={() => open(d)}></button>
            <span class="mini"><DeviceArt kind={d.kind} finish={d.finish} layout={d.layout} vendor={d.vendor} model={d.model} /></span>
            <span class="name"><strong>{title(d)}</strong><span class="dim">{d.vendor}</span></span>
            <Status device={d} />
            {@render actions(d)}
          </li>
        {/each}
      </ul>
    {:else}
      <div class="grid">
        {#each layout as row, i (i)}
          <div class="row" style:height={`${rowH}px`}>
            {#each row as d (d.id)}
              <article class="tile" style:flex-grow={span(d)}>
                <button class="hit" aria-label={t("Abrir {d}", { d: title(d) })} onclick={() => open(d)}></button>
                <h2>{title(d)}</h2>
                <Status device={d} />
                <span class="pic" data-umx-id={`art-${d.id}`}><DeviceArt kind={d.kind} finish={d.finish} layout={d.layout} vendor={d.vendor} model={d.model} /></span>
                {@render actions(d)}
              </article>
            {/each}
          </div>
        {/each}
      </div>
    {/if}
  </div>
</section>

<style>
  section { display: grid; grid-template-rows: auto minmax(0, 1fr); height: 100%; }
  .bar { display: flex; justify-content: flex-end; gap: 4px; padding-bottom: 10px; }
  .bar .btn { color: var(--dim); }
  .bar .on { color: var(--text); }
  .scroll { overflow: auto; min-height: 0; border-radius: var(--r); }
  .grid { display: grid; gap: 20px; }
  .row { display: flex; gap: 20px; }
  .tile { position: relative; border-radius: var(--r); background: var(--tile); }
  article.tile {
    flex: 1 1 0; min-width: 0; display: grid; grid-template-rows: auto auto minmax(0, 1fr) auto; gap: 4px; padding: clamp(14px, 1.3vw, 24px);
    background: radial-gradient(75% 58% at 50% 56%, var(--tile-lit), var(--tile)); overflow: hidden;
  }
  h2 { font-size: clamp(16px, 1.18vw + 2px, 25px); line-height: 1.2; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .hit { position: absolute; inset: 0; border-radius: inherit; }
  .hit:hover { box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--text) 22%, transparent); }
  .hit:focus-visible { outline-offset: -3px; }
  .tile > :global(.status), h2, .pic, .mini, .name { pointer-events: none; }
  .pic { min-height: 0; margin: 4px 0; filter: drop-shadow(0 14px 16px rgb(0 0 0 / 0.38)); }
  .pic :global(.art) { transition: transform 0.35s cubic-bezier(0.2, 0.9, 0.3, 1.2); }
  article:hover .pic :global(.art) { transform: translateY(-4px) scale(1.025); }
  .acts { position: relative; display: flex; justify-content: flex-end; gap: 8px; min-height: 38px; pointer-events: none; }
  .acts .btn { pointer-events: auto; background: color-mix(in srgb, var(--tile) 70%, transparent); }
  .acts .btn:hover { background: var(--accent); border-color: transparent; color: var(--on-accent); }
  .list { display: grid; gap: 10px; }
  .list .tile { display: grid; grid-template-columns: 76px minmax(0, 1fr) 150px 140px; align-items: center; gap: 20px; height: 82px; padding: 8px 20px 8px 14px; }
  .mini { height: 64px; }
  .name { display: grid; }
  .name strong { font-weight: 640; font-size: 16px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .empty { display: grid; place-content: center; justify-items: center; gap: 8px; height: 100%; text-align: center; }
  @media (prefers-reduced-motion: reduce) { .pic :global(.art) { transition: none; } }
</style>
