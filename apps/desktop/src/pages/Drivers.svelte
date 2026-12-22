<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../lib/i18n.svelte.ts";
  import { app, text, title } from "../lib/state.svelte.ts";
  import type { Software } from "../lib/types.ts";
  import Dialog from "../ui/Dialog.svelte";
  import Icon from "../ui/Icon.svelte";

  let list = $state<Software[] | null>(null);
  let error = $state("");
  let asking = $state<Software | null>(null);
  let all = $state(false);
  const mine = $derived(list?.filter((s) => s.devices.length || s.installed || s.transfer) ?? []);
  const others = $derived(list?.filter((s) => !mine.includes(s)) ?? []);
  async function load() {
    try { list = await app.api.call<Software[]>("drivers.list"); error = ""; } catch (e) { error = t(text(e)); }
  }
  onMount(() => {
    void load();
    const offs = [
      app.api.on("drivers", (l) => (list = l)),
      app.api.on("transfer", ({ id, transfer }) => { const s = list?.find((x) => x.id === id); if (s) s.transfer = transfer; }),
    ];
    return () => offs.forEach((f) => f());
  });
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
  <article class="card soft">
    <div class="what">
      <h2>{s.name}</h2>
      <p class="dim">{s.vendor}{#if s.devices.length}. {t("Para {d}", { d: s.devices.join(", ") })}{/if}</p>
      <p class="st">
        {#if s.installed}<span class="ok"><Icon name="check" size={16} />{t("Instalado")}{s.installed.version ? ` ${s.installed.version}` : ""}</span>
        {:else}<span class="dim">{t(s.kind === "web" ? "Funciona no navegador" : "Não instalado")}</span>{/if}
        {#if s.update}<span class="new">{t("Versão {v} disponível", { v: s.download!.version })}</span>{/if}
        {#if s.running}<span class="dim">{t("Aberto agora; pode disputar o controle do aparelho com o CHICO HUB")}</span>{/if}
      </p>
      {#if s.notice}<p class="warn">{t(s.notice)}</p>{/if}
      {#if j?.state === "ready" && j.signer}<p class="dim">{t("Assinatura digital válida: {s}", { s: j.signer })}</p>{:else if j?.state === "ready"}<p class="dim">{t("Arquivo idêntico ao publicado pelo fabricante")}</p>{/if}
      {#if j?.state === "done"}<p class="ok">{t(j.reboot ? "Instalado. Reinicie o Windows para concluir." : "Instalado")}</p>{/if}
      {#if j?.error}<p class="bad" role="alert">{t(j.error)}</p>{/if}
    </div>
    <div class="acts">
      {#if j?.state === "downloading"}
        <div class="prog"><progress max={j.total ?? undefined} value={j.total ? j.received : undefined}></progress><span class="num dim">{mb(j.received)}{j.total ? ` / ${mb(j.total)}` : ""} MB</span></div>
        <button class="btn quiet" onclick={() => act("cancel", s)}>{t("Cancelar")}</button>
      {:else if j?.state === "verifying" || j?.state === "installing"}
        <span class="spin"></span><span class="dim">{t(j.state === "verifying" ? "Conferindo a assinatura" : "Instalador aberto")}</span>
      {:else}
        {#if s.launchable}<button class="btn quiet" onclick={() => act("open", s, { what: "app" })}>{t("Abrir")}</button>{/if}
        <button class="btn quiet" onclick={() => act("open", s, { what: "page" })}><Icon name="link" size={17} />{t("Página oficial")}</button>
        {#if j?.state === "ready"}<button class="btn primary" onclick={() => (s.download?.format === "zip" ? install(s) : (asking = s))}>{t(s.download?.format === "zip" ? "Mostrar arquivo" : "Instalar")}</button>
        {:else if s.download && (!s.installed || s.update) && j?.state !== "done"}<button class="btn" class:primary={s.update} onclick={() => act("download", s)}>{t(j?.state === "failed" ? "Tentar de novo" : "Baixar")}</button>{/if}
      {/if}
    </div>
  </article>
{/snippet}

<section class="page">
  <header><h1>{t("Drivers")}</h1></header>
  <div class="scroll">
    {#if error}<div class="empty"><h2>{error}</h2><button class="btn" onclick={load}>{t("Tentar de novo")}</button></div>
    {:else if !list}<div class="empty"><span class="spin"></span></div>
    {:else}
      <h2 class="sub">{t("Software dos fabricantes")}</h2>
      {#each mine as s (s.id)}{@render item(s)}{:else}<p class="dim">{t("Nenhum software de fabricante instalado ou indicado para os seus aparelhos.")}</p>{/each}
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
      <button class="btn quiet more" aria-expanded={all} onclick={() => (all = !all)}><Icon name="chevron" />{t(all ? "Ocultar os outros fabricantes" : "Mostrar os outros fabricantes")}</button>
      {#if all}{#each others as s (s.id)}{@render item(s)}{/each}{/if}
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
  .soft { display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: 12px 24px; padding-block: 18px; }
  .what { display: grid; gap: 3px; min-width: 0; }
  .what p { max-width: 75ch; }
  .soft h2 { font-size: 18px; }
  .st { display: flex; flex-wrap: wrap; gap: 2px 18px; }
  .st span { display: inline-flex; align-items: center; gap: 6px; }
  .new { color: var(--accent-text); }
  .acts { display: flex; align-items: center; gap: 8px; }
  .prog { display: grid; gap: 5px; width: clamp(150px, 16vw, 240px); font-size: 13px; }
  .tbl { padding: 6px 0; overflow-x: auto; }
  .more { justify-self: start; color: var(--dim); }
  .more :global(svg) { transition: transform 0.2s; }
  .more[aria-expanded="true"] :global(svg) { transform: rotate(180deg); }
  @container page (max-width: 812px) { .soft { grid-template-columns: minmax(0, 1fr); } .acts { flex-wrap: wrap; margin-left: -14px; } }
</style>
