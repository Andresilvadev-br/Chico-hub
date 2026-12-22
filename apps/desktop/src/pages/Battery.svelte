<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { count, pill } from "../lib/motion.svelte.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import type { BatteryView } from "../lib/types.ts";
  import Cell from "../ui/Cell.svelte";
  import DeviceArt from "../ui/DeviceArt.svelte";
  import History from "../ui/History.svelte";

  let views = $state<BatteryView[]>([]);
  let days = $state(7);
  /** Quem precisa de tomada primeiro vem no alto. */
  const list = $derived(app.devices.filter((d) => d.battery).sort((a, b) => (a.battery!.percent ?? 101) - (b.battery!.percent ?? 101)));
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
    {#if list.length}<div class="seg" role="radiogroup" aria-label={t("Período")} use:pill={() => days}>{#each [[1, "24 horas"], [7, "7 dias"]] as const as [n, l] (n)}<button role="radio" aria-checked={days === n} onclick={() => (days = n)}>{t(l)}</button>{/each}</div>{/if}
  </header>
  <div class="scroll">
    {#each list as d (d.id)}
      {@const v = views.find((x) => x.device === d.id)}
      {@const b = d.battery!}
      <article class="card" class:off={!d.connected}>
        <span class="pic"><DeviceArt kind={d.kind} finish={d.finish} vendor={d.vendor} model={d.model} layout={d.layout} /></span>
        <div class="now">
          <div class="head"><h2>{title(d)}</h2><p class="dim small">{d.connected ? ago(b.at) : `${t("Desconectado")}, ${ago(b.at)}`}</p></div>
          <p class="big num" class:low={b.percent !== null && b.percent <= 20 && !b.charging} class:out={b.percent !== null && b.percent <= 10 && !b.charging}>
            {#if b.percent === null}–{:else}<span use:count={() => ({ v: b.percent!, f: (n) => String(Math.round(n)) })}></span><small>%</small>{/if}</p>
          <Cell percent={b.percent} charging={b.charging} />
          <p class="say">{#if b.charging}{t("Carregando")}{:else if v?.analysis.hours_left}{left(v.analysis.hours_left)}{:else}<span class="dim">{t("A estimativa aparece depois de uma hora de uso com a carga caindo.")}</span>{/if}
            {#if b.from_voltage}<span class="dim">{t("Percentual calculado pela tensão")}</span>{/if}</p>
        </div>
        {#if v?.history.length}<div class="past"><History data={v.history} {days} locale={app.settings.language} /></div>{/if}
      </article>
    {:else}
      <div class="empty"><h2>{t("Nenhum aparelho com bateria")}</h2><p class="dim">{t("Aparelhos sem fio que informam a carga aparecem aqui quando conectados.")}</p></div>
    {/each}
  </div>
</section>

<style>
  .card { display: grid; grid-template-columns: clamp(110px, 13vw, 230px) minmax(230px, 0.62fr) minmax(0, 1fr); align-items: center; gap: clamp(18px, 2.4vw, 48px); }
  .off .pic { opacity: 0.5; }
  .pic { height: clamp(140px, 22vh, 250px); }
  .now { display: grid; gap: 10px; min-width: 0; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 0 14px; }
  .big { font-size: clamp(54px, 5.200vw, 104px); font-stretch: 112%; font-weight: 700; line-height: 0.95; letter-spacing: -0.03em; }
  .big small { font-size: 0.42em; font-weight: 600; color: var(--dim); margin-left: 0.08em; letter-spacing: 0; }
  .low { color: var(--warn); }
  .out { color: var(--bad); }
  .small { font-size: 13px; }
  .say { display: grid; }
  @container page (max-width: 912px) { .card { grid-template-columns: 110px minmax(0, 1fr); } .past { grid-column: 1 / -1; } }
</style>
