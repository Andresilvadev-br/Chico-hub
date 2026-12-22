<script lang="ts">
  import { isSample } from "./lib/api.ts";
  import { t } from "./lib/i18n.svelte.ts";
  import { go } from "./lib/nav.ts";
  import { app, text } from "./lib/state.svelte.ts";
  import type { PageName } from "./lib/state.svelte.ts";
  import Audio from "./pages/Audio.svelte";
  import Battery from "./pages/Battery.svelte";
  import Compat from "./pages/Compat.svelte";
  import Device from "./pages/Device.svelte";
  import Diag from "./pages/Diag.svelte";
  import Drivers from "./pages/Drivers.svelte";
  import Home from "./pages/Home.svelte";
  import Lighting from "./pages/Lighting.svelte";
  import Profiles from "./pages/Profiles.svelte";
  import Settings from "./pages/Settings.svelte";
  import Dialog from "./ui/Dialog.svelte";
  import Icon, { type IconName } from "./ui/Icon.svelte";
  import Menu from "./ui/Menu.svelte";

  let wide = $state(localStorage.getItem("nav-wide") === "1");
  const nav: { name: PageName; icon: IconName; label: string }[] = [
    { name: "home", icon: "home", label: "Início" },
    { name: "audio", icon: "mixer", label: "Áudio" },
    { name: "lighting", icon: "lighting", label: "Iluminação" },
    { name: "battery", icon: "battery", label: "Bateria" },
    { name: "profiles", icon: "profiles", label: "Perfis" },
    { name: "drivers", icon: "drivers", label: "Drivers" },
    { name: "diag", icon: "diag", label: "Diagnóstico" },
    { name: "compat", icon: "compat", label: "Compatibilidade" },
    { name: "settings", icon: "settings", label: "Configurações" },
  ];
  const PAGES = { audio: Audio, lighting: Lighting, battery: Battery, profiles: Profiles, drivers: Drivers, diag: Diag, compat: Compat, settings: Settings };
  let asking = $state(false);
  let updating = $state(false);
  let failed = $state("");
  async function update() {
    updating = true;
    failed = "";
    try {
      await app.api.updateInstall();
    } catch (e) {
      failed = t("A atualização não foi concluída: {e}. A versão atual continua funcionando.", { e: text(e) });
    }
    updating = false;
    app.progress = null;
  }
  const native = "__TAURI_INTERNALS__" in window;
  async function win(op: "minimize" | "toggleMaximize" | "close") {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow()[op]();
  }
  let fatal = $state("");
  app.start().catch((e) => (fatal = text(e)));
  const device = $derived(app.page.name === "device" ? app.devices.find((d) => d.id === (app.page as { id: string }).id) : undefined);
</script>

<div class="shell" class:wide>
  <nav aria-label={t("Menu")}>
    <button class="item" onclick={() => { wide = !wide; localStorage.setItem("nav-wide", wide ? "1" : "0"); }} aria-expanded={wide} title={t(wide ? "Recolher menu" : "Expandir menu")}>
      <Icon name="menu" size={22} /><span class="lbl brand">CHICO HUB</span>
    </button>
    {#each nav as n (n.name)}
      <button class="item" class:end={n.name === "settings"} data-page={n.name} aria-current={app.page.name === n.name || (n.name === "home" && app.page.name === "device") ? "page" : undefined} title={t(n.label)} onclick={() => go({ name: n.name })}>
        <Icon name={n.icon} size={22} /><span class="lbl">{t(n.label)}</span>
      </button>
    {/each}
  </nav>

  <div class="col">
    <header data-tauri-drag-region>
      {#if isSample}<span class="sample">{t("Dados de amostra")}</span>{/if}
      {#if app.update}<button class="btn primary upd" onclick={() => (asking = true)}><Icon name="drivers" size={18} />{t("Atualizar para {v}", { v: app.update.version })}</button>{/if}
      <div class="profile">
        <Menu label={t("Perfil")} icon="sensor" value={app.activeProfile} options={app.profiles.map((p) => ({ value: p.id, label: p.name }))}
          onselect={(id) => void app.run("profiles.activate", { id })} />
      </div>
      {#if native}
        <div class="win">
          <button aria-label={t("Minimizar")} onclick={() => win("minimize")}><Icon name="minimize" size={18} /></button>
          <button aria-label={t("Maximizar")} onclick={() => win("toggleMaximize")}><Icon name="maximize" size={16} /></button>
          <button aria-label={t("Fechar")} onclick={() => win("close")}><Icon name="close" size={18} /></button>
        </div>
      {/if}
    </header>
    <main>
      {#if app.ready}
        {#if app.page.name !== "home" && app.page.name !== "device"}{@const Page = PAGES[app.page.name]}<Page />{:else if device}{#key device.id}<Device {device} group={(app.page as { group?: never }).group} />{/key}{:else}<Home />{/if}
      {:else if fatal}<div class="empty"><h2>{t("O CHICO HUB não conseguiu iniciar")}</h2><p class="dim">{fatal}</p></div>
      {/if}
    </main>
  </div>
</div>

{#if app.toast}<div class="toast" class:badt={app.toast.bad} role={app.toast.bad ? "alert" : "status"}>{app.toast.text}<button aria-label={t("Fechar")} onclick={() => (app.toast = null)}><Icon name="close" size={16} /></button></div>{/if}
{#if asking && app.update}
  <Dialog title={t("CHICO HUB {v}", { v: app.update.version })} onclose={() => (asking = false)}>
    {#if app.update.notes}<p class="notes">{app.update.notes}</p>{/if}
    <p class="dim">{t("O CHICO HUB baixa a versão nova, confere a assinatura, instala por cima e abre de novo. Seus perfis e configurações continuam.")}</p>
    {#if updating}<progress max={app.progress?.total ?? undefined} value={app.progress?.total ? app.progress.received : undefined}></progress>{/if}
    {#if failed}<p class="bad" role="alert">{failed}</p>{/if}
    {#snippet actions()}
      <button class="btn quiet" disabled={updating} onclick={() => (asking = false)}>{t("Depois")}</button>
      <button class="btn primary" disabled={updating} onclick={update}>{t(updating ? "Atualizando" : "Atualizar agora")}</button>
    {/snippet}
  </Dialog>
{/if}

<style>
  .toast { position: fixed; z-index: 40; left: 50%; bottom: 28px; transform: translateX(-50%); display: flex; align-items: center; gap: 14px; max-width: min(640px, calc(100vw - 40px)); padding: 12px 12px 12px 20px; border-radius: 12px; border: 1px solid var(--line); background: var(--raised); box-shadow: var(--shadow); animation: up 0.18s ease-out; }
  .toast button { display: grid; place-items: center; width: 28px; height: 28px; color: var(--dim); }
  .badt { border-color: var(--bad); }
  @keyframes up { from { opacity: 0; transform: translate(-50%, 10px); } }
  .notes { white-space: pre-line; user-select: text; }
  .item.end { margin-top: auto; }
  .upd { min-height: 42px; }
  .shell { display: grid; grid-template-columns: 72px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); height: 100%; }
  .shell.wide { grid-template-columns: 224px minmax(0, 1fr); }
  nav { display: flex; flex-direction: column; gap: 4px; padding: 16px 12px; min-height: 0; overflow: hidden auto; scrollbar-width: none; }
  .item { display: flex; align-items: center; gap: 14px; flex: none; height: 46px; padding: 0 13px; border-radius: 11px; color: var(--dim); font-weight: 560; overflow: hidden; white-space: nowrap; transition: color 0.15s, background 0.15s; }
  .item:hover { color: var(--text); }
  .item[aria-current] { color: var(--text); background: var(--tile); }
  .item[aria-current] :global(svg) { color: var(--accent-text); }
  .item:first-child { margin-bottom: 14px; color: var(--text); }
  .lbl { opacity: 0; transition: opacity 0.15s; }
  .wide .lbl { opacity: 1; }
  .brand { font-stretch: 125%; font-weight: 760; letter-spacing: 0.02em; }
  .col { display: grid; grid-template-rows: auto minmax(0, 1fr); min-width: 0; }
  header { display: flex; align-items: center; justify-content: flex-end; gap: 14px; height: 74px; padding: 0 var(--gap) 0 0; }
  .profile { width: clamp(220px, 20vw, 320px); }
  .sample { margin-right: auto; padding: 3px 10px; border-radius: 6px; background: color-mix(in srgb, var(--warn) 18%, transparent); color: var(--warn); font-size: 13px; font-weight: 560; }
  .win { display: flex; }
  .win button { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 8px; color: var(--dim); }
  .win button:hover { background: var(--raised); color: var(--text); }
  /* As páginas se ajustam ao espaço que sobra ao lado do menu, aberto ou fechado. */
  main { container: page / inline-size; position: relative; min-height: 0; padding: 0 var(--gap) var(--gap) 0; overflow: hidden; }
  @media (max-height: 640px) { .item { height: 40px; } nav { gap: 2px; } .item:first-child { margin-bottom: 8px; } header { height: 62px; } }
  @media (max-width: 900px) { .profile { flex: 0 1 220px; width: auto; min-width: 130px; } .sample { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; } .upd { padding: 0 12px; font-size: 14px; } }
</style>
