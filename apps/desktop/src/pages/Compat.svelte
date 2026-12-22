<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import type { CatalogEntry, Device, Kind } from "../lib/types.ts";
  import Icon from "../ui/Icon.svelte";

  type Level = Device["level"];
  export const LEVELS: Record<Level, [string, string]> = {
    green: ["Validado", "Todos os ajustes conferidos em um aparelho físico."],
    yellow: ["Ajustes pelo CHICO HUB", "Protocolo implementado a partir de fonte pública, ainda sem conferência física."],
    blue: ["Reconhecido", "Identificação e diagnóstico aqui; ajustes no software do fabricante."],
    gray: ["Fora do catálogo", "Só o que o Windows informa. Nenhum comando é enviado."],
  };
  const KINDS: Record<Kind, string> = { mouse: "Mouse", keyboard: "Teclado", headset: "Headset", headphones: "Fone", microphone: "Microfone", controller: "Controle", webcam: "Webcam", monitor: "Monitor", mousepad: "Mousepad", audio_interface: "Interface de áudio", receiver: "Receptor", other: "Outro" };
  let list = $state<CatalogEntry[]>([]);
  let q = $state("");
  const norm = (s: string) => s.toLowerCase().normalize("NFD").replace(/[̀-ͯ]/g, "");
  const found = $derived.by(() => {
    const w = norm(q).split(/\s+/).filter(Boolean);
    return list.filter((e) => { const h = norm(`${e.vendor} ${e.model} ${t(KINDS[e.kind])} ${e.vid} ${e.pids.join(" ")}`); return w.every((x) => h.includes(x)); });
  });
  const native = $derived(list.filter((e) => e.protocol).length);
  onMount(async () => { list = (await app.run<CatalogEntry[]>("compat.catalog")) ?? []; });
</script>

{#snippet badge(l: Level)}<span class="lv {l}"><i></i>{t(LEVELS[l][0])}</span>{/snippet}

<section class="page">
  <header><h1>{t("Compatibilidade")}</h1><button class="btn" onclick={() => app.run("compat.export", {}, "Relatório salvo, sem número de série nem apelido")}>{t("Exportar relatório")}</button></header>
  <div class="scroll">
    <article class="card">
      <h2>{t("Seus aparelhos")}</h2>
      {#if app.devices.length}<ul>{#each app.devices as d (d.id)}<li><span><strong>{title(d)}</strong><span class="dim">{d.vendor}</span></span>{@render badge(d.level)}<span class="dim why">{t(LEVELS[d.level][1])}</span></li>{/each}</ul>
      {:else}<p class="dim">{t("Nenhum aparelho detectado")}</p>{/if}
    </article>
    <article class="card">
      <div class="find"><h2>{t("Catálogo")}</h2>
        <p class="dim num">{t("{n} modelos com ajustes, {m} só reconhecidos", { n: native, m: list.length - native })}</p>
        <label class="field search"><Icon name="search" size={16} /><input type="search" bind:value={q} placeholder={t("Procurar marca, modelo ou VID")} /></label></div>
      <div class="tbl"><table>
        <thead><tr><th>{t("Marca")}</th><th>{t("Modelo")}</th><th>{t("Tipo")}</th><th>VID:PID</th><th>{t("Nível")}</th></tr></thead>
        <tbody>{#each found as e (e.vendor + e.model + e.vid + e.pids)}<tr><td>{e.vendor}</td><td>{t(e.model)}</td><td>{t(KINDS[e.kind])}</td><td class="num dim">{e.vid}:{e.pids[0]}{e.pids.length > 1 ? ` +${e.pids.length - 1}` : ""}</td><td>{@render badge(e.level)}</td></tr>{/each}</tbody>
      </table></div>
      {#if list.length && !found.length}<p class="dim">{t("Nenhum modelo com esse nome. Um aparelho fora do catálogo ainda aparece no Início quando conectado.")}</p>{/if}
    </article>
  </div>
</section>

<style>
  .card { display: grid; gap: 14px; min-width: 0; }
  li { display: grid; grid-template-columns: minmax(180px, 0.8fr) 220px minmax(0, 1.2fr); align-items: center; gap: 20px; padding: 11px 0; border-top: 1px solid var(--line); }
  li:first-child { border: 0; }
  li > span:first-child { display: grid; min-width: 0; }
  .why { font-size: 14px; }
  .lv { display: inline-flex; align-items: center; gap: 9px; white-space: nowrap; }
  .lv i { width: 10px; height: 10px; border-radius: 50%; background: var(--dim); }
  .green i { background: var(--good); }
  .yellow i { background: var(--warn); }
  .blue i { background: var(--accent-text); }
  .find { display: flex; align-items: center; gap: 8px 20px; flex-wrap: wrap; }
  .search { display: flex; align-items: center; gap: 9px; margin-left: auto; width: clamp(240px, 26vw, 360px); color: var(--dim); }
  .search input { flex: 1; min-width: 0; border: 0; outline: 0; background: none; color: var(--text); user-select: text; }
  .tbl { overflow-x: auto; margin: 0 -8px; }
  tr { content-visibility: auto; }
  @container page (max-width: 912px) { li { grid-template-columns: minmax(0, 1fr) auto; gap: 4px 20px; } .why { grid-column: 1 / -1; } .search { margin: 0; width: 100%; } }
</style>
