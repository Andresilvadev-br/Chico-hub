<script lang="ts" module>
  import type { Finish, Kind } from "../lib/types.ts";
  const files = import.meta.glob<string>("../assets/devices/*.webp", { eager: true, query: "?url", import: "default" });
  /** Tinta multiplicada sobre a versão clara. `null` usa o render original. */
  export const FINISH: Record<Finish, { tint: string | null; swatch: string; label: string }> = {
    graphite: { tint: null, swatch: "#33373f", label: "Grafite" },
    white: { tint: null, swatch: "#eef0f3", label: "Branco" },
    pink: { tint: "#ff3f86", swatch: "#f0397c", label: "Rosa" },
    lilac: { tint: "#b9b0ff", swatch: "#aea6f2", label: "Lilás" },
    blue: { tint: "#4c84ff", swatch: "#3f76f5", label: "Azul" },
    green: { tint: "#58d79a", swatch: "#4bc78b", label: "Verde" },
    red: { tint: "#ff4a3d", swatch: "#e8402f", label: "Vermelho" },
    black: { tint: null, swatch: "#17191d", label: "Preto" },
    default: { tint: null, swatch: "#5b626d", label: "Padrão" },
    yellow: { tint: "#ffd04a", swatch: "#f5c437", label: "Amarelo" },
  };
</script>

<script lang="ts">
  import { bigger, photo, photosOf } from "../lib/photo.ts";
  let { kind, finish, layout = "60", vendor = "", model = "", large = false, isPhoto = $bindable(false) }: { kind: Kind; finish: Finish; layout?: string; vendor?: string | null; model?: string | null; /** Busca também a versão de maior resolução. */ large?: boolean; isPhoto?: boolean } = $props();
  const real = $derived.by(() => {
    const v = photosOf({ vendor: vendor ?? "", model: model ?? "" });
    return v.find((x) => x.color === (finish === "graphite" ? "black" : finish)) ?? v[0];
  });
  let src = $state("");
  let failed = $state(false);
  /** Só busca a foto de quem está perto de aparecer na tela. */
  let near = $state(false);
  function watch(el: HTMLElement) {
    const io = new IntersectionObserver((e) => { if (e.some((x) => x.isIntersecting)) { near = true; io.disconnect(); } }, { rootMargin: "300px" });
    io.observe(el);
    return { destroy: () => io.disconnect() };
  }
  $effect(() => {
    if (!near) return;
    const u = real?.url;
    failed = false;
    if (!u) { src = ""; return; }
    let live = true;
    const holes = kind === "headset" || kind === "headphones";
    photo(u, holes).then((s) => {
      if (!live) return;
      src = s;
      const hd = large ? bigger(u) : null;
      // Falhar na versão grande não importa: a normal já está na tela.
      if (hd) photo(hd, holes).then((s) => { if (live) src = s; }, () => {});
    }, () => { if (live) { failed = true; src = ""; } });
    return () => { live = false; };
  });
  $effect(() => { isPhoto = !!real && !failed; });
  const base = $derived(kind === "keyboard" ? `keyboard_${layout === "full" ? "full" : "tkl"}` : kind);
  const url = (v: string) => files[`../assets/devices/${base}-${v}.webp`]!;
  const f = $derived(FINISH[finish]);
</script>

<span class="art" use:watch>
  {#if real && !failed}
    {#if src}<img class="photo" {src} alt="" draggable="false" />{/if}
  {:else}
  <img src={url(["graphite", "black", "default"].includes(finish) ? "dark" : "light")} alt="" draggable="false" />
  {#if f.tint}
    <span class="tint" style:background={f.tint} style:mask-image={`url("${url("mask")}")`}></span>
  {/if}
  {/if}
</span>

<style>
  .art { position: relative; display: grid; isolation: isolate; width: 100%; height: 100%; min-height: 0; }
  img, .tint { grid-area: 1 / 1; width: 100%; height: 100%; min-height: 0; min-width: 0; }
  img { object-fit: contain; }
  .photo { animation: in 0.25s ease-out; }
  @keyframes in { from { opacity: 0; } }
  .tint { mix-blend-mode: multiply; mask-size: contain; mask-position: center; mask-repeat: no-repeat; }
</style>
