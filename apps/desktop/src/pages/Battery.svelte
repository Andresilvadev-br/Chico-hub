<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import type { BatteryView } from "../lib/types.ts";
  import DeviceArt from "../ui/DeviceArt.svelte";
  import History from "../ui/History.svelte";
  import Menu from "../ui/Menu.svelte";

  let views = $state<BatteryView[]>([]);
  let days = $state<"1" | "7">("7");
  const list = $derived(app.devices.filter((d) => d.battery));
  $effect(() => {
    void app.devices;
    void app.api.call<BatteryView[]>("battery.overview").then((v) => (views = v), () => {});
  });
  function left(h: number) {
    if (h >= 48) return t("cerca de {n} dias de uso", { n: Math.round(h / 24) });
    return t("cerca de {n} h de uso", { n: Math.max(1, Math.round(h)) });
  }
  function ago(at: number) {
    const m = Math.round((Date.now() - at) / 60_000);
    return m < 2 ? t("lido agora") : m < 90 ? t("lido há {n} min", { n: m }) : t("lido há {n} h", { n: Math.round(m / 60) });
  }
</script>

<section class="page">
  <header><h1>{t("Bateria")}</h1>
    {#if list.length}<div class="w"><Menu label={t("Período")} value={days} options={[{ value: "1", label: t("Últimas 24 horas") }, { value: "7", label: t("Últimos 7 dias") }]} onselect={(v) => (days = v)} /></div>{/if}
  </header>
  <div class="scroll">
    {#each list as d (d.id)}
      {@const v = views.find((x) => x.device === d.id)}
      {@const b = d.battery!}
      <article class="card">
        <div class="id">
          <span class="pic"><DeviceArt kind={d.kind} finish={d.finish} vendor={d.vendor} model={d.model} layout={d.layout} /></span>
          <div>
            <h2>{title(d)}</h2>
            <p class="big num" class:low={b.percent !== null && b.percent <= 20 && !b.charging}>{b.percent === null ? "–" : `${b.percent}%`}</p>
            <p>{#if b.charging}{t("Carregando")}{:else if v?.analysis.hours_left}{left(v.analysis.hours_left)}{:else}<span class="dim">{t("A estimativa aparece depois de uma hora de uso com a carga caindo.")}</span>{/if}</p>
            <p class="dim small">{d.connected ? ago(b.at) : `${t("Desconectado")}, ${ago(b.at)}`}{#if b.from_voltage}. {t("Percentual calculado pela tensão")}{/if}</p>
          </div>
        </div>
        {#if v?.history.length}<History data={v.history} days={Number(days)} locale={app.settings.language} />{/if}
      </article>
    {:else}
      <div class="empty"><h2>{t("Nenhum aparelho com bateria")}</h2><p class="dim">{t("Aparelhos sem fio que informam a carga aparecem aqui quando conectados.")}</p></div>
    {/each}
  </div>
</section>

<style>
  .w { width: 210px; }
  .card { display: grid; grid-template-columns: minmax(300px, 0.7fr) minmax(0, 1fr); align-items: center; gap: var(--gap); }
  .id { display: grid; grid-template-columns: 120px minmax(0, 1fr); gap: 20px; align-items: center; }
  .pic { height: 130px; }
  .big { font-size: 40px; font-stretch: 112%; font-weight: 700; line-height: 1.15; }
  .low { color: var(--warn); }
  .small { font-size: 13px; }
  @container page (max-width: 912px) { .card { grid-template-columns: minmax(0, 1fr); } }
</style>
