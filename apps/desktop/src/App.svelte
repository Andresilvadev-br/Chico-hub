<script lang="ts">
  import { lamp } from "./lib/ambient.ts";
  import { isSample } from "./lib/api.ts";
  import { t } from "./lib/i18n.svelte.ts";
  import { D, gsap, motion, pill, play } from "./lib/motion.svelte.ts";
  import { go } from "./lib/nav.ts";
  import { arrive, leave } from "./lib/scenes.ts";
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
  import Intro from "./ui/Intro.svelte";
  import Keep from "./ui/Keep.svelte";
  import Logo from "./ui/Logo.svelte";
  import Menu from "./ui/Menu.svelte";
  import Tip from "./ui/Tip.svelte";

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
  const view = $derived(app.page.name === "device" ? (device ? device.id : "home") : app.page.name);
  // Aparelho retirado com a tela dele aberta: volta ao início em vez de mostrar uma tela vazia.
  $effect(() => { if (app.page.name === "device" && app.scanned && !device) void go({ name: "home" }); });
  function toast(el: HTMLElement) {
    play("toast", (tl) => tl.fromTo(el, { opacity: 0, y: motion.px(18), scale: 0.97, xPercent: -50 }, { opacity: 1, y: 0, scale: 1, xPercent: -50, duration: D.open }));
  }
  const bye = (el: HTMLElement) => { const d = motion.d(D.micro); gsap.to(el, { opacity: 0, y: 10, duration: d }); return { duration: d * 1000 }; };
</script>

<div class="amb" use:lamp aria-hidden="true"><i></i><i></i></div>
<div class="shell" class:wide>
  <nav aria-label={t("Menu")} use:pill={() => [app.page.name, wide]}>
    <div class="brand"><span class="brandmark"><Logo size={32} /></span><span class="lbl">CHICO HUB</span></div>
    {#each nav as n (n.name)}
      <button class="item" class:end={n.name === "settings"} data-page={n.name} aria-current={app.page.name === n.name || (n.name === "home" && app.page.name === "device") ? "page" : undefined} title={wide ? undefined : t(n.label)} onclick={() => go({ name: n.name })}>
        <Icon name={n.icon} size={22} /><span class="lbl">{t(n.label)}</span>
      </button>
    {/each}
  </nav>

  <div class="col">
    <header data-tauri-drag-region>
      <button class="btn icon quiet" onclick={() => { wide = !wide; localStorage.setItem("nav-wide", wide ? "1" : "0"); }} aria-expanded={wide} aria-label={t(wide ? "Recolher menu" : "Expandir menu")} title={t(wide ? "Recolher menu" : "Expandir menu")}><Icon name="menu" size={22} /></button>
      {#if isSample}<span class="sample">{t("Dados de amostra")}</span>{/if}
      <span class="fill" data-tauri-drag-region></span>
      {#if app.update}<button class="btn primary upd" onclick={() => (asking = true)}><Icon name="drivers" size={18} />{t("Atualizar para {v}", { v: app.update.version })}</button>{/if}
      <div class="profile">
        <Menu label={t("Perfil")} icon="sensor" value={app.activeProfile} options={app.profiles.map((p) => ({ value: p.id, label: p.name }))}
          onselect={(id) => void app.run("profiles.activate", { id })} />
      </div>
      {#if native}
        <div class="win">
          <button aria-label={t("Minimizar")} onclick={() => win("minimize")}><Icon name="minimize" size={18} /></button>
          <button aria-label={t("Maximizar")} onclick={() => win("toggleMaximize")}><Icon name="maximize" size={16} /></button>
          <button class="shut" aria-label={t("Fechar")} onclick={() => win("close")}><Icon name="close" size={18} /></button>
        </div>
      {/if}
    </header>
    <main>
      {#if app.ready}
        {#key view}
          <div class="view" out:leave|global use:arrive={view === "home" ? "home" : device ? "device" : (app.page.name as PageName)}>
            {#if device}<Device {device} group={(app.page as { group?: never }).group} />{:else if app.page.name !== "home" && app.page.name !== "device"}{@const Page = PAGES[app.page.name]}<Page />{:else}<Home />{/if}
          </div>
        {/key}
      {:else if fatal}<div class="empty"><h2>{t("O CHICO HUB não conseguiu iniciar")}</h2><p class="dim">{fatal}</p></div>
      {/if}
    </main>
  </div>
</div>
{#if app.ready && app.intro}<Intro ondone={() => (app.intro = false)} />{/if}
<Tip />
{#if app.trial}{#key app.trial.at}<Keep seconds={app.trial.seconds} />{/key}{/if}

{#if app.toast}{#key app.toast}<div class="toast" class:badt={app.toast.bad} use:toast out:bye|global role={app.toast.bad ? "alert" : "status"}><span class="ti" aria-hidden="true"><Icon name={app.toast.bad ? "close" : "check"} size={15} /></span>{app.toast.text}<button aria-label={t("Fechar")} onclick={() => (app.toast = null)}><Icon name="close" size={16} /></button></div>{/key}{/if}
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
  .amb { position: fixed; inset: 0; z-index: -1; overflow: hidden; opacity: var(--lamp); pointer-events: none; }
  .amb i { position: absolute; left: 0; top: 0; width: 1500px; height: 1100px; opacity: 0; background: radial-gradient(closest-side, var(--c, #5f7fc4), color-mix(in srgb, var(--c, #5f7fc4) 38%, transparent) 38%, color-mix(in srgb, var(--c, #5f7fc4) 10%, transparent) 70%, transparent); }
  .toast { position: fixed; z-index: 40; left: 50%; bottom: 28px; display: flex; align-items: center; gap: 12px; max-width: min(640px, calc(100vw - 40px)); padding: 11px 12px 11px 14px; border-radius: 14px; background: var(--raised); box-shadow: var(--metal), var(--shadow); }
  .toast button { display: grid; place-items: center; flex: none; width: 28px; height: 28px; color: var(--dim); }
  .ti { display: grid; place-items: center; flex: none; width: 26px; height: 26px; border-radius: 50%; background: color-mix(in srgb, var(--good) 20%, transparent); color: var(--good); }
  .badt .ti { background: color-mix(in srgb, var(--bad) 22%, transparent); color: var(--bad); }
  .notes { white-space: pre-line; user-select: text; }
  .item.end { margin-top: auto; }
  .upd { min-height: 42px; }
  .shell { display: grid; grid-template-columns: 76px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); height: 100%; }
  .shell.wide { grid-template-columns: 224px minmax(0, 1fr); }
  nav { position: relative; display: flex; flex-direction: column; gap: 4px; padding: 16px 14px; min-height: 0; overflow: hidden auto; scrollbar-width: none; box-shadow: inset -1px 0 0 color-mix(in srgb, var(--text) 6%, transparent); }
  nav > :global(.pill) { border-radius: 12px; background: var(--surface); box-shadow: var(--metal); }
  .brand { display: flex; align-items: center; gap: 14px; flex: none; height: 46px; padding: 0 11px; margin-bottom: 14px; overflow: hidden; white-space: nowrap; font-stretch: 125%; font-weight: 760; letter-spacing: 0.04em; }
  .item { position: relative; display: flex; align-items: center; gap: 14px; flex: none; height: 46px; padding: 0 13px; border-radius: 12px; color: var(--dim); font-weight: 560; overflow: hidden; white-space: nowrap; }
  .item :global(svg) { transition: scale 0.14s var(--ease); }
  .item:hover { color: var(--text); }
  .item:hover :global(svg) { scale: 1.1; }
  .item:active :global(svg) { scale: 0.92; }
  .item[aria-current] { color: var(--text); }
  .item[aria-current] :global(svg) { color: var(--accent-text); }
  .lbl { opacity: 0; transition: opacity 0.18s; }
  .wide .lbl { opacity: 1; }
  .col { display: grid; grid-template-rows: auto minmax(0, 1fr); min-width: 0; }
  header { display: flex; align-items: center; gap: 14px; height: 70px; padding: 0 var(--gap) 0 12px; }
  .fill { flex: 1; align-self: stretch; }
  .profile { width: clamp(220px, 20vw, 320px); }
  .sample { padding: 3px 10px; border-radius: 6px; background: color-mix(in srgb, var(--warn) 18%, transparent); color: var(--warn); font-size: 13px; font-weight: 560; }
  .win { display: flex; }
  .win button { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 9px; color: var(--dim); }
  .win button:hover { background: var(--raised); color: var(--text); }
  .win button:active { scale: 0.9; }
  .win .shut:hover { background: #c42b1c; color: #fff; }
  /* As páginas se ajustam ao espaço que sobra ao lado do menu, aberto ou fechado. */
  main { container: page / inline-size; position: relative; min-height: 0; overflow: hidden; }
  .view { position: absolute; inset: 0 var(--gap) var(--gap) var(--gap); }
  .view[inert] { pointer-events: none; }
  @media (max-height: 640px) { .item { height: 40px; } nav { gap: 2px; } .brand { margin-bottom: 6px; } header { height: 58px; } }
  @media (max-width: 900px) { .profile { flex: 0 1 220px; width: auto; min-width: 130px; } .sample { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; } .upd { padding: 0 12px; font-size: 14px; } .fill { flex: 0 1 0; } .sample { margin-right: auto; } }
</style>
