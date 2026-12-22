<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { fold, shuffle, unfold } from "../lib/motion.svelte.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import type { Software } from "../lib/types.ts";
  import Dialog from "../ui/Dialog.svelte";
  import Icon from "../ui/Icon.svelte";
  import StepIcon, { type Step } from "../ui/StepIcon.svelte";

  const list = $derived(app.software);
  let asking = $state<Software | null>(null);
  let all = $state(false);
  let open = $state("");
  let busy = $state(false);
  /** Fila: o que está em andamento, o que espera uma decisão, o que falta e o que já está em dia. */
  function rank(s: Software) {
    const j = s.transfer?.state;
    if (j === "installing") return 0;
    if (j === "verifying" || j === "downloading") return 1;
    if (j === "ready" || j === "failed") return 2;
    if (j === "done") return 3;
    if (s.update) return 4;
    return s.installed ? 6 : 5;
  }
  const mine = $derived((list ?? []).filter((s) => s.devices.length || s.installed || s.transfer).sort((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name)));
  const others = $derived((list ?? []).filter((s) => !mine.includes(s)));
  const doing = $derived(mine.filter((s) => rank(s) < 2).length);
  const news = $derived(mine.filter((s) => s.update && !s.transfer).length);
  function step(s: Software): Step {
    const j = s.transfer;
    if (j) return j.state === "downloading" ? "down" : j.state === "verifying" || j.state === "ready" ? "verify" : j.state === "installing" ? "install" : j.state === "failed" ? "fail" : j.reboot ? "reboot" : "done";
    return s.update ? "down" : s.installed ? "done" : "missing";
  }
  function said(s: Software): string {
    const j = s.transfer;
    if (j) return t({ downloading: "Baixando", verifying: "Conferindo a assinatura", ready: "Pronto para instalar", installing: "Instalador aberto", failed: "Não deu certo", done: j.reboot ? "Instalado. Reinicie o Windows para concluir." : "Instalado" }[j.state]);
    if (s.update) return t("Versão {v} disponível", { v: s.download!.version });
    if (s.installed) return t("Instalado");
    return t(s.kind === "web" ? "Funciona no navegador" : "Não instalado");
  }
  async function look() {
    busy = true;
    await app.loadSoftware();
    busy = false;
  }
  const mb = (n: number) => (n / 1048576).toLocaleString(app.settings.language, { maximumFractionDigits: n < 1e8 ? 1 : 0 });
  const act = (cmd: string, s: Software, more: object = {}) => app.run(`drivers.${cmd}`, { id: s.id, ...more });
  async function install(s: Software) {
    asking = null;
    await act("install", s);
  }
  const usable = (v: string | null) => (v && !v.startsWith("(") ? v : null);
</script>

{#snippet item(s: Software)}
  {@const j = s.transfer}
  {@const k = step(s)}
  <article class="card soft" data-flip-id={s.id}>
    <StepIcon step={k} progress={j?.state === "downloading" && j.total ? j.received / j.total : null} busy={j?.state === "downloading" || j?.state === "verifying" || j?.state === "installing"} />
    <div class="what">
      <h2>{s.name}</h2>
      <p class="st" class:ok={k === "done"} class:bad={k === "fail"} class:new={s.update && !j} class:warn={k === "reboot"}>{said(s)}
        {#if j?.state === "downloading"}<span class="num dim">{mb(j.received)}{j.total ? ` / ${mb(j.total)}` : ""} MB</span>{/if}</p>
      <p class="dim">{s.devices.length ? t("Para {d}", { d: s.devices.join(", ") }) : s.vendor}</p>
      {#if s.running}<p class="warn">{t("Aberto agora; pode disputar o controle do aparelho com o CHICO HUB")}</p>{/if}
      {#if j?.error}<p class="bad" role="alert" in:unfold>{t(j.error)}</p>{/if}
    </div>
    <div class="acts">
      {#if j?.state === "downloading"}<button class="btn" onclick={() => act("cancel", s)}>{t("Cancelar")}</button>
      {:else if j?.state !== "verifying" && j?.state !== "installing"}
        {#if s.launchable}<button class="btn quiet" onclick={() => act("open", s, { what: "app" })}>{t("Abrir")}</button>{/if}
        {#if j?.state === "ready"}<button class="btn primary" onclick={() => (s.download?.format === "zip" ? install(s) : (asking = s))}>{t(s.download?.format === "zip" ? "Mostrar arquivo" : "Instalar")}</button>
        {:else if s.download && (!s.installed || s.update) && j?.state !== "done"}<button class="btn" class:primary={s.update} onclick={() => act("download", s)}>{t(j?.state === "failed" ? "Tentar de novo" : s.update ? "Atualizar" : "Baixar")}</button>
        {:else if !s.download && !s.installed}<button class="btn" onclick={() => act("open", s, { what: "page" })}><Icon name="link" size={17} />{t("Página oficial")}</button>{/if}
      {/if}
      <button class="btn icon quiet exp" aria-label={t("Detalhes de {n}", { n: s.name })} title={t("Detalhes")} aria-expanded={open === s.id} onclick={() => (open = open === s.id ? "" : s.id)}><Icon name="chevron" size={18} /></button>
    </div>
    {#if open === s.id}
      <div class="det" in:unfold out:fold>
        <dl>
          <div><dt>{t("Fabricante")}</dt><dd>{s.vendor}</dd></div>
          <div><dt>{t("Versão instalada")}</dt><dd class="num">{s.installed ? s.installed.version || t("Não informada") : t("Nenhuma")}</dd></div>
          {#if s.installed?.publisher}<div><dt>{t("Editor registrado no Windows")}</dt><dd>{s.installed.publisher}</dd></div>{/if}
          <div><dt>{t("Download conferido")}</dt><dd class="num">{s.download ? `${s.download.version} (${s.download.format})` : t("Só pela página do fabricante")}</dd></div>
          {#if j?.signer || j?.state === "ready"}<div><dt>{t("Conferência")}</dt><dd>{j.signer ? t("Assinatura digital válida: {s}", { s: j.signer }) : t("Arquivo idêntico ao publicado pelo fabricante")}</dd></div>{/if}
        </dl>
        {#if s.notice}<p class="warn">{t(s.notice)}</p>{/if}
        <button class="btn" onclick={() => act("open", s, { what: "page" })}><Icon name="link" size={17} />{t("Página oficial")}</button>
      </div>
    {/if}
  </article>
{/snippet}

<section class="page">
  <header><h1>{t("Drivers")}</h1>
    {#if list}<p class="dim">{doing ? t("{n} em andamento", { n: doing }) : news ? t(news === 1 ? "{n} atualização disponível" : "{n} atualizações disponíveis", { n: news }) : t("Tudo em dia")}</p>{/if}
    <button class="btn" disabled={busy || !list} onclick={look}><span class="go" class:run={busy}><Icon name="refresh" size={17} /></span>{t(busy ? "Procurando" : "Procurar de novo")}</button></header>
  <div class="scroll" use:shuffle={{ select: ".soft", order: () => mine.map((s) => s.id).join() }}>
    {#if app.softwareError}<div class="empty"><StepIcon step="fail" /><h2>{app.softwareError}</h2><button class="btn" onclick={look}>{t("Tentar de novo")}</button></div>
    {:else if !list}<div class="empty"><StepIcon step="search" busy /><h2>{t("Procurando programas e drivers")}</h2></div>
    {:else}
      {#each mine as s (s.id)}{@render item(s)}{:else}<p class="dim lone">{t("Nenhum software de fabricante instalado ou indicado para os seus aparelhos.")}</p>{/each}
      <h2 class="sub">{t("Drivers em uso no Windows")}</h2>
      {#if app.devices.length}
        <div class="card tbl"><table>
          <thead><tr><th>{t("Aparelho")}</th><th>{t("Fornecedor")}</th><th>{t("Versão")}</th><th>{t("Data")}</th><th>{t("Estado")}</th></tr></thead>
          <tbody>{#each app.devices as d (d.id)}<tr>
            <td>{title(d)}</td><td>{usable(d.driver.provider) ?? "–"}</td><td class="num">{d.driver.version ?? "–"}</td>
            <td class="num">{d.driver.date ? new Date(`${d.driver.date}T12:00`).toLocaleDateString(app.settings.language) : "–"}</td>
            <td>{#if d.driver.problem}<span class="bad">{t("Problema {n} no Gerenciador de Dispositivos", { n: d.driver.problem })}</span>{:else}{t("Funcionando")}{/if}</td>
          </tr>{/each}</tbody>
        </table></div>
      {:else}<p class="dim">{t("Nenhum aparelho detectado")}</p>{/if}
      <button class="btn quiet more" aria-expanded={all} onclick={() => (all = !all)}><Icon name="chevron" size={18} />{t(all ? "Ocultar os outros fabricantes" : "Mostrar os outros fabricantes")}</button>
      {#if all}<div class="rest" in:unfold out:fold>{#each others as s (s.id)}{@render item(s)}{/each}</div>{/if}
    {/if}
  </div>
</section>

{#if asking}
  {@const s = asking}
  <Dialog title={t("Instalar {n}?", { n: s.name })} onclose={() => (asking = null)}>
    <p>{t("O instalador do fabricante vai abrir e o Windows vai pedir a sua permissão.")}</p>
    {#if s.transfer?.signer}<p class="dim">{t("Assinatura digital válida: {s}", { s: s.transfer.signer })}</p>{/if}
    {#if s.notice}<p class="warn">{t(s.notice)}</p>{/if}
    {#snippet actions()}
      <button class="btn quiet" onclick={() => (asking = null)}>{t("Cancelar")}</button>
      <button class="btn primary" onclick={() => install(s)}>{t("Instalar")}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .soft { display: grid; grid-template-columns: 52px minmax(0, 1fr) auto; align-items: center; gap: 0 20px; padding-block: 16px; }
  .what { display: grid; gap: 2px; min-width: 0; }
  .soft h2 { font-size: 18px; }
  .st { display: flex; flex-wrap: wrap; gap: 0 14px; font-weight: 560; }
  .new { color: var(--accent-text); }
  .acts { display: flex; align-items: center; gap: 6px; }
  .det { grid-column: 2 / -1; display: grid; gap: 14px; justify-items: start; padding-top: 16px; }
  dl { display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 12px 28px; margin: 0; width: 100%; }
  dt { color: var(--dim); font-size: 14px; }
  dd { margin: 0; overflow-wrap: anywhere; user-select: text; }
  .rest { display: grid; gap: 14px; }
  .go { display: grid; }
  .go.run { animation: turn 0.9s linear infinite; }
  @keyframes turn { to { transform: rotate(1turn); } }
  .tbl { padding: 6px 0; overflow-x: auto; }
  .more { justify-self: start; color: var(--dim); }
  .more :global(svg), .exp :global(svg) { transition: transform 0.22s var(--ease); }
  .more[aria-expanded="true"] :global(svg), .exp[aria-expanded="true"] :global(svg) { transform: rotate(180deg); }
  @container page (max-width: 762px) { .soft { grid-template-columns: 52px minmax(0, 1fr); } .acts { grid-column: 2; flex-wrap: wrap; margin-top: 8px; } .det { grid-column: 1 / -1; } }
  .lone { padding: 6px 4px; }
</style>
