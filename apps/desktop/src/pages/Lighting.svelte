<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import Controls from "../ui/Controls.svelte";
  import DeviceArt from "../ui/DeviceArt.svelte";
  const list = $derived(app.devices.filter((d) => d.groups.includes("lighting")));
</script>

<section class="page">
  <header><h1>{t("Iluminação")}</h1></header>
  <div class="scroll">
    {#each list as d (d.id)}
      <article class="card">
        <div class="id"><span class="pic"><DeviceArt kind={d.kind} finish={d.finish} vendor={d.vendor} model={d.model} layout={d.layout} /></span><h2>{title(d)}</h2><p class="dim">{d.vendor}</p></div>
        <Controls device={d} only="lighting" />
      </article>
    {:else}
      <div class="empty"><h2>{t("Nenhum aparelho com luz controlável")}</h2><p class="dim">{t("Aparelhos cuja iluminação o CHICO HUB sabe controlar aparecem aqui. Nos demais, a luz fica no software do fabricante.")}</p></div>
    {/each}
  </div>
</section>

<style>
  .card { display: grid; grid-template-columns: minmax(200px, 0.42fr) minmax(0, 1fr); gap: calc(var(--gap) * 1.5); }
  .id { text-align: center; }
  .pic { display: block; height: 170px; margin-bottom: 10px; }
  @container page (max-width: 672px) { .card { grid-template-columns: minmax(0, 1fr); } .pic { height: 120px; } }
</style>
