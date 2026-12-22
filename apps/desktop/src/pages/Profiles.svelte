<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { D, fold, gsap, motion, pill, rise, unfold } from "../lib/motion.svelte.ts";
  import { app, title } from "../lib/state.svelte.ts";
  import type { Profile } from "../lib/types.ts";
  import Dialog from "../ui/Dialog.svelte";
  import DeviceArt from "../ui/DeviceArt.svelte";
  import Icon from "../ui/Icon.svelte";
  import Toggle from "../ui/Toggle.svelte";

  let sel = $state(app.activeProfile);
  let removing = $state(false);
  let file: HTMLInputElement;
  const p = $derived(app.profiles.find((x) => x.id === sel) ?? app.profiles[0]);
  const save = (patch: Partial<Profile>) => app.run<string>("profiles.save", { profile: { ...$state.snapshot(p), ...patch } });
  async function create() {
    const id = await app.run<string>("profiles.save", { profile: { name: t("Novo perfil"), enabled: true } });
    if (id) sel = id;
  }
  function addExe(name: string) {
    const n = name.trim();
    if (n && !p!.executables.some((x) => x.toLowerCase() === n.toLowerCase())) void save({ executables: [...p!.executables, n] });
  }
  async function remove() {
    removing = false;
    const id = p!.id;
    sel = "global";
    await app.run("profiles.delete", { id });
  }
  let first = true;
  const enter = (el: HTMLElement) => { if (!first) rise([...el.children] as HTMLElement[], { x: 16, y: 0, d: 0.28 }); first = false; };
  const pop = (el: HTMLElement) => { const d = motion.d(D.micro); gsap.fromTo(el, { scale: 0.8, opacity: 0 }, { scale: 1, opacity: 1, duration: d, ease: "pop", clearProps: "transform,opacity" }); return { duration: d * 1000 }; };
  const saved = $derived(Object.entries(p?.devices ?? {}).map(([id, v]) => ({ id, name: app.devices.find((d) => d.id === id), n: Object.keys(v).length })));
</script>

<section class="page">
  <header><h1>{t("Perfis")}</h1><button class="btn" onclick={create}><Icon name="plus" size={18} />{t("Novo perfil")}</button></header>
  <div class="cols">
    <ul class="list" use:pill={() => [p?.id, app.profiles.length]}>
      {#each app.profiles as x (x.id)}
        <li in:unfold out:fold><button class="it" aria-current={p?.id === x.id} onclick={() => (sel = x.id)}><strong>{x.name}</strong><span class="dim">{app.activeProfile === x.id ? t("Em uso") : x.executables.length ? x.executables.join(", ") : t(x.id === "global" ? "Vale quando nenhum outro está ativo" : "Só ativado à mão")}</span></button></li>
      {/each}
    </ul>
    {#if p}
      {#key p.id}
        <div class="scroll" use:enter>
          <article class="card">
            <div class="top">
              {#if p.id === "global"}<h2>{p.name}</h2>{:else}<input class="name" value={p.name} aria-label={t("Nome do perfil")} maxlength="40" onchange={(e) => { if (e.currentTarget.value.trim()) void save({ name: e.currentTarget.value.trim() }); else e.currentTarget.value = p.name; }} />{/if}
              {#if p.id !== "global"}<button class="btn icon quiet" aria-label={t("Apagar perfil")} title={t("Apagar perfil")} onclick={() => (removing = true)}><Icon name="trash" /></button>{/if}
              <button class="btn primary" disabled={app.activeProfile === p.id} onclick={() => app.run("profiles.activate", { id: p.id })}>{t(app.activeProfile === p.id ? "Em uso" : "Ativar")}</button>
            </div>
          </article>
          {#if p.id !== "global"}
            <article class="card">
              <div class="line"><div><h2>{t("Ativar junto com um programa")}</h2><p class="dim">{t("O perfil entra quando o programa abre em primeiro plano e sai quando ele fecha.")}</p></div><Toggle label={t("Ativar junto com um programa")} on={p.enabled} onclick={() => save({ enabled: !p.enabled })} /></div>
              {#if !app.settings.auto_profiles}<p class="warn">{t("A troca automática de perfis está desligada nas Configurações.")}</p>{/if}
              <ul class="exes">{#each p.executables as x (x)}<li in:pop>{x}<button aria-label={`${t("Remover")}: ${x}`} onclick={() => save({ executables: p.executables.filter((y) => y !== x) })}><Icon name="close" size={14} /></button></li>{/each}</ul>
              <div class="add">
                <input class="field" placeholder="cs2.exe" aria-label={t("Nome do programa")} onkeydown={(e) => { if (e.key === "Enter") { addExe(e.currentTarget.value); e.currentTarget.value = ""; } }} />
                <button class="btn" onclick={() => file.click()}>{t("Escolher programa")}</button>
                <input type="file" accept=".exe" hidden bind:this={file} onchange={() => { addExe(file.files?.[0]?.name ?? ""); file.value = ""; }} />
              </div>
              <div class="line"><div><h3>{t("Prioridade")}</h3><p class="dim">{t("Com dois programas abertos, vale o perfil de número maior.")}</p></div>
                <input class="field prio num" type="number" min="0" max="99" value={p.priority} aria-label={t("Prioridade")} onchange={(e) => save({ priority: Math.min(99, Math.max(0, Math.round(+e.currentTarget.value || 0))) })} /></div>
            </article>
          {/if}
          <article class="card">
            <div class="line"><div><h2>{t("Ajustes guardados")}</h2><p class="dim">{t("Copia para este perfil como os aparelhos conectados e o áudio estão agora.")}</p></div>
              <button class="btn" onclick={() => app.run("profiles.capture", { id: p.id }, "Ajustes guardados no perfil")}>{t("Guardar ajustes atuais")}</button></div>
            {#if saved.length || p.audio}
              <ul class="saved">{#each saved as s (s.id)}<li><span class="dev">{#if s.name}<i><DeviceArt kind={s.name.kind} finish={s.name.finish} vendor={s.name.vendor} model={s.name.model} layout={s.name.layout} /></i>{title(s.name)}{:else}{t("Aparelho desconectado")}{/if}</span><span class="dim num">{t(s.n === 1 ? "{n} ajuste" : "{n} ajustes", { n: s.n })}</span></li>{/each}
                {#if p.audio}<li><span class="dev"><i><Icon name="mixer" size={26} /></i>{t("Áudio")}</span><span class="dim">{t("Volumes e saída padrão")}</span></li>{/if}</ul>
            {:else}<p class="dim">{t("Nada guardado ainda. Ativar este perfil não muda nenhum aparelho.")}</p>{/if}
          </article>
        </div>
      {/key}
    {/if}
  </div>
</section>
{#if removing && p}
  <Dialog title={t("Apagar {n}?", { n: p.name })} onclose={() => (removing = false)}>
    <p>{t("Os ajustes guardados nele deixam de existir. Os aparelhos ficam como estão.")}</p>
    {#snippet actions()}<button class="btn quiet" onclick={() => (removing = false)}>{t("Cancelar")}</button><button class="btn danger" onclick={remove}>{t("Apagar perfil")}</button>{/snippet}
  </Dialog>
{/if}

<style>
  .cols > .scroll { max-width: 1500px; }
  .cols { display: grid; grid-template-columns: clamp(220px, 22vw, 340px) minmax(0, 1fr); gap: var(--gap); min-height: 0; }
  .list { position: relative; overflow: auto; display: grid; align-content: start; gap: 8px; }
  .list :global(.pill) { border-radius: var(--r); background: var(--surface); box-shadow: var(--metal), inset 0 0 0 1.5px var(--accent-text); }
  .it { position: relative; display: grid; gap: 1px; width: 100%; padding: 13px 16px; border-radius: var(--r); text-align: left; }
  .it span, .it strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .it span { font-size: 14px; }
  .it:not([aria-current="true"]):hover { background: color-mix(in srgb, var(--text) 6%, transparent); }
  .card { display: grid; gap: 16px; }
  .top { display: flex; align-items: center; gap: 10px; }
  .top h2, .name { flex: 1; min-width: 0; font-size: 24px; }
  .name { font-stretch: 112%; font-weight: 680; border: 0; border-bottom: 1px solid var(--line); background: none; padding: 4px 0; outline: 0; user-select: text; }
  .name:focus { border-color: var(--accent-text); }
  .line { display: flex; align-items: center; justify-content: space-between; gap: 24px; }
  .line p { max-width: 60ch; }
  .exes { display: flex; flex-wrap: wrap; gap: 8px; }
  .exes:empty { display: none; }
  .exes li { display: flex; align-items: center; gap: 4px; height: 34px; padding: 0 4px 0 13px; border-radius: 9px; background: var(--raised); border: 1px solid var(--line); }
  .exes button { display: grid; place-items: center; width: 26px; height: 28px; color: var(--dim); }
  .add { display: flex; gap: 8px; }
  .add .field { flex: 1; max-width: 320px; }
  .line .prio { width: 78px; text-align: right; }
  .dev { display: flex; align-items: center; gap: 16px; font-weight: 560; }
  .dev i { display: grid; place-items: center; width: 64px; height: 52px; }
  .saved li { display: flex; align-items: center; justify-content: space-between; gap: 20px; padding: 10px 0; border-top: 1px solid var(--line); }
  @container page (max-width: 912px) { .cols { grid-template-columns: 180px minmax(0, 1fr); } .line { flex-wrap: wrap; gap: 12px; } .line > div { flex: 1 1 240px; } }
</style>
