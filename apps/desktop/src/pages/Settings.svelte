<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { motion, pill } from "../lib/motion.svelte.ts";
  import { app, text } from "../lib/state.svelte.ts";
  import type { Settings } from "../lib/types.ts";
  import Toggle from "../ui/Toggle.svelte";

  const s = $derived(app.settings);
  const ACCENTS = ["#2f6bff", "#8b5cf6", "#e2447c", "#e5502e", "#d98a00", "#1f9d61", "#0d93ad"];
  let checking = $state(false);
  let file: HTMLInputElement;
  async function check() {
    checking = true;
    try {
      app.update = await app.api.updateCheck();
      if (!app.update) app.say("Você já está na versão mais nova");
    } catch (e) {
      app.say(text(e), true);
    }
    checking = false;
  }
  const AMOUNT = [[0, "Desligadas"], [0.6, "Suaves"], [1, "Completas"]] as const;
  const amount = $derived(s.motion === 0 ? 0 : s.motion < 0.8 ? 0.6 : 1);
  const LEVEL = [["auto", "Automático"], ["eco", "Econômico"], ["balanced", "Equilibrado"], ["high", "Alto"], ["ultra", "Ultra"]] as const;
  const ABOUT = {
    eco: "Agora no Econômico: sem 3D nem reflexos.",
    balanced: "Agora no Equilibrado: 3D e profundidade, sem partículas.",
    high: "Agora no Alto: luz que acompanha o cursor e sombras.",
    ultra: "Agora no Ultra: todos os efeitos na resolução cheia da tela.",
  };
  type Flag = { [K in keyof Settings]: Settings[K] extends boolean ? K : never }[keyof Settings];
  const START: [Flag, string, string][] = [
    ["autostart", "Iniciar com o Windows", ""],
    ["start_minimized", "Iniciar na bandeja", "Ao ligar o computador, abre sem mostrar a janela."],
    ["close_to_tray", "Continuar na bandeja ao fechar", "Mantém os perfis automáticos e os avisos de bateria funcionando."],
    ["auto_profiles", "Trocar perfis automaticamente", "Observa qual programa está em primeiro plano."],
    ["eco", "Economia", "Lê a bateria dos aparelhos a cada 10 minutos em vez de 5."],
  ];
  const NOTE: [keyof Settings["notifications"], string][] = [["battery", "Bateria baixa"], ["connection", "Aparelho conectado ou desconectado"], ["downloads", "Download pronto para instalar"], ["profiles", "Troca de perfil"]];
  const alert = (n: number) => app.set({ battery_alerts: s.battery_alerts.includes(n) ? s.battery_alerts.filter((x) => x !== n) : [...s.battery_alerts, n] });
  async function restore() {
    const f = file.files?.[0];
    if (f) await app.run("backup.import", { text: await f.text() }, "Backup restaurado");
    file.value = "";
  }
</script>

{#snippet flag(label: string, help: string, on: boolean, f: () => void)}
  <div class="line"><div><h3>{t(label)}</h3>{#if help}<p class="dim">{t(help)}</p>{/if}</div><Toggle label={t(label)} {on} onclick={f} /></div>
{/snippet}

<section class="page">
  <header><h1>{t("Configurações")}</h1></header>
  <div class="scroll"><div class="cols">
    <article class="card">
      <h2>{t("Aparência")}</h2>
      <div class="line"><h3>{t("Tema")}</h3><div class="seg" role="radiogroup" aria-label={t("Tema")} use:pill={() => s.theme}>{#each [["dark", "Escuro"], ["light", "Claro"]] as const as [k, l] (k)}<button role="radio" aria-checked={s.theme === k} onclick={() => app.set({ theme: k })}>{t(l)}</button>{/each}</div></div>
      <div class="line"><h3>{t("Cor de destaque")}</h3><div class="sw" role="radiogroup" aria-label={t("Cor de destaque")}>{#each ACCENTS as c (c)}<button role="radio" aria-checked={s.accent === c} aria-label={c} style:background={c} onclick={() => app.set({ accent: c })}></button>{/each}</div></div>
    </article>
    <article class="card">
      <h2>{t("Movimento e efeitos")}</h2>
      <div class="line"><h3>{t("Animações")}</h3><div class="seg" role="radiogroup" aria-label={t("Animações")} use:pill={() => amount}>{#each AMOUNT as [v, l] (v)}<button role="radio" aria-checked={amount === v} onclick={() => app.set({ motion: v })}>{t(l)}</button>{/each}</div></div>
      <div class="stack"><h3>{t("Qualidade visual")}</h3>
        <div class="seg" role="radiogroup" aria-label={t("Qualidade visual")} use:pill={() => s.quality}>{#each LEVEL as [v, l] (v)}<button role="radio" aria-checked={s.quality === v} onclick={() => app.set({ quality: v })}>{t(l)}</button>{/each}</div>
        <p class="dim">{t(ABOUT[motion.level])}</p></div>
      {@render flag("Abertura ao iniciar", "Três segundos, só na primeira janela. Qualquer clique ou tecla pula.", s.intro, () => app.set({ intro: !s.intro }))}
      <button class="btn see" disabled={motion.off} onclick={() => (app.intro = true)}>{t("Ver a abertura")}</button>
    </article>
    <article class="card">
      <h2>{t("Atualizações")}</h2>
      <div class="line"><div><h3>CHICO HUB {app.version}</h3><p class="dim">{t("As versões novas são instaladas por cima, daqui de dentro. Perfis e configurações continuam.")}</p></div>
        <button class="btn" disabled={checking} onclick={check}>{t(checking ? "Procurando" : "Procurar agora")}</button></div>
      {@render flag("Procurar versões novas sozinho", "Consulta a página de versões no GitHub a cada seis horas. Nada é instalado sem você pedir.", s.check_updates, () => app.set({ check_updates: !s.check_updates }))}
    </article>
    <article class="card">
      <h2>{t("Funcionamento")}</h2>
      {#each START as [k, l, h] (k)}{@render flag(l, h, s[k], () => app.set({ [k]: !s[k] }))}{/each}
    </article>
    <article class="card">
      <h2>{t("Notificações")}</h2>
      {#each NOTE as [k, l] (k)}{@render flag(l, "", s.notifications[k], () => app.set({ notifications: { ...$state.snapshot(s.notifications), [k]: !s.notifications[k] } }))}{/each}
      <div class="line"><h3>{t("Avisar quando a bateria chegar a")}</h3><div class="seg">{#each [30, 20, 10, 5] as n (n)}<button class="num" aria-pressed={s.battery_alerts.includes(n)} aria-checked={s.battery_alerts.includes(n)} role="checkbox" disabled={!s.notifications.battery} onclick={() => alert(n)}>{n}%</button>{/each}</div></div>
    </article>
    <article class="card">
      <h2>{t("Backup")}</h2>
      <div class="line"><p class="dim">{t("Perfis, apelidos e configurações em um arquivo só.")}</p>
        <div class="two"><button class="btn quiet" onclick={() => file.click()}>{t("Restaurar")}</button><button class="btn" onclick={() => app.run("backup.export", {}, "Backup salvo")}>{t("Salvar backup")}</button></div></div>
      <input type="file" accept=".json" hidden bind:this={file} onchange={restore} />
    </article>
  </div></div>
</section>

<style>
  .cols { columns: 440px; column-gap: 14px; }
  .card { display: grid; gap: 20px; break-inside: avoid; margin-bottom: 14px; }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 24px; min-height: 38px; }
  .line p { max-width: 52ch; font-size: 14px; }
  .line .seg { flex: none; }
  .stack .seg button { padding: 0 7px; font-size: 14px; }
  .stack { display: grid; gap: 10px; }
  .stack p { font-size: 14px; }
  .see { justify-self: start; }
  .two { display: flex; gap: 8px; flex: none; }
  .sw { display: flex; gap: 11px; }
  .sw button { width: 26px; height: 26px; border-radius: 50%; transition: transform 0.16s var(--ease); }
  .sw button:hover { transform: scale(1.14); }
  .sw [aria-checked="true"] { outline: 2px solid var(--text); outline-offset: 2px; }
  @container page (max-width: 532px) { .line { flex-wrap: wrap; } }
</style>
