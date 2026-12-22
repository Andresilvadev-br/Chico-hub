<script lang="ts">
  import { isSample } from "./lib/api.ts";
  import { t } from "./lib/i18n.svelte.ts";
  import { go } from "./lib/nav.ts";
  import { app } from "./lib/state.svelte.ts";
  import Audio from "./pages/Audio.svelte";
  import Device from "./pages/Device.svelte";
  import Home from "./pages/Home.svelte";
  import Icon, { type IconName } from "./ui/Icon.svelte";
  import Menu from "./ui/Menu.svelte";

  let wide = $state(false);
  const nav: { name: "home" | "audio"; icon: IconName; label: string }[] = [
    { name: "home", icon: "home", label: "Início" },
    { name: "audio", icon: "mixer", label: "Áudio" },
  ];
  const native = "__TAURI_INTERNALS__" in window;
  async function win(op: "minimize" | "toggleMaximize" | "close") {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow()[op]();
  }
  void app.start();
  const device = $derived(app.page.name === "device" ? app.devices.find((d) => d.id === (app.page as { id: string }).id) : undefined);
</script>

<div class="shell" class:wide>
  <nav aria-label={t("Menu")}>
    <button class="item" onclick={() => (wide = !wide)} aria-expanded={wide} title={t(wide ? "Recolher menu" : "Expandir menu")}>
      <Icon name="menu" size={22} /><span class="lbl brand">CHICO HUB</span>
    </button>
    {#each nav as n (n.name)}
      <button class="item" aria-current={app.page.name === n.name || (n.name === "home" && app.page.name === "device") ? "page" : undefined} title={t(n.label)} onclick={() => go({ name: n.name })}>
        <Icon name={n.icon} size={22} /><span class="lbl">{t(n.label)}</span>
      </button>
    {/each}
  </nav>

  <div class="col">
    <header data-tauri-drag-region>
      {#if isSample}<span class="sample">{t("Dados de amostra")}</span>{/if}
      <div class="profile">
        <Menu label={t("Perfil")} icon="sensor" value={app.activeProfile} options={app.profiles.map((p) => ({ value: p.id, label: p.name }))}
          onselect={(id) => { app.activeProfile = id; void app.api.setProfile(id); }} />
      </div>
      {#if native}
        <div class="win">
          <button aria-label="Minimizar" onclick={() => win("minimize")}><Icon name="minimize" size={18} /></button>
          <button aria-label="Maximizar" onclick={() => win("toggleMaximize")}><Icon name="maximize" size={16} /></button>
          <button aria-label="Fechar" onclick={() => win("close")}><Icon name="close" size={18} /></button>
        </div>
      {/if}
    </header>
    <main>
      {#if app.ready}
        {#if app.page.name === "audio"}<Audio />{:else if device}{#key device.id}<Device {device} group={(app.page as { group?: never }).group} />{/key}{:else}<Home />{/if}
      {/if}
    </main>
  </div>
</div>

<style>
  .shell { display: grid; grid-template-columns: 72px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); height: 100%; }
  .shell.wide { grid-template-columns: 212px minmax(0, 1fr); }
  nav { display: flex; flex-direction: column; gap: 4px; padding: 16px 12px; }
  .item { display: flex; align-items: center; gap: 14px; height: 46px; padding: 0 13px; border-radius: 11px; color: var(--dim); font-weight: 560; overflow: hidden; white-space: nowrap; transition: color 0.15s, background 0.15s; }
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
  main { position: relative; min-height: 0; padding: 0 var(--gap) var(--gap) 0; overflow: hidden; }
</style>
