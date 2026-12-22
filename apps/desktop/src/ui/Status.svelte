<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import type { Connection, Device } from "../lib/types.ts";
  import Icon, { type IconName } from "./Icon.svelte";
  let { device }: { device: Device } = $props();
  const CONN: Record<Connection, string> = {
    usb: "Cabo USB", wireless: "Sem fio", bluetooth: "Bluetooth", display: "Cabo de vídeo", internal: "Interno", unknown: "Conexão desconhecida",
  };
  const b = $derived(device.battery);
  const low = $derived(!!b && b.percent !== null && b.percent <= 20 && !b.charging);
</script>

<div class="status">
  {#if b}
    <span class="bat" class:low title={b.percent === null ? t("Carregando") : t("Bateria em {n}%", { n: b.percent })}>
      <svg width="24" height="14" viewBox="0 0 24 14" aria-hidden="true">
        <rect x=".75" y=".75" width="19.500" height="12.500" rx="3.500" fill="none" stroke="currentColor" stroke-width="1.500" />
        <path d="M22.300 5v4" stroke="currentColor" stroke-width="1.800" stroke-linecap="round" />
        <rect class="fill" x="3" y="3" width={Math.max(1.5, 15 * ((b.percent ?? 0) / 100))} height="8" rx="1.500" />
      </svg>
      {#if b.percent !== null}<span class="num">{b.percent}%</span>{/if}
      {#if b.charging}<Icon name="bolt" size={15} /><span class="sr">{t("Carregando")}</span>{/if}
    </span>
  {/if}
  <span title={t(CONN[device.connection])}><Icon name={device.connection as IconName} size={17} /><span class="sr">{t(CONN[device.connection])}</span></span>
</div>

<style>
  .status { display: flex; align-items: center; gap: 12px; color: var(--dim); font-weight: 520; min-height: 20px; }
  .status > span, .bat { display: inline-flex; align-items: center; gap: 7px; }
  .fill { fill: var(--good); }
  .low { color: var(--warn); }
  .low .fill { fill: var(--warn); }
</style>
