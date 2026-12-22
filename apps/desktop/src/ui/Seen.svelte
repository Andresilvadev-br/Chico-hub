<script lang="ts">
  import { t } from "../lib/i18n.svelte.ts";
  import { app, text } from "../lib/state.svelte.ts";
  import type { Seen } from "../lib/types.ts";
  /** `moving`: número USB do aparelho que está mandando movimento ou clique agora. */
  let { moving = null }: { moving?: string | null } = $props();
  let list = $state<Seen[] | null>(null);
  let error = $state("");
  let copied = $state(false);
  const KIND = [["Mouse", "Mouse"], ["Keyboard", "Teclado"], ["AudioEndpoint", "Som"], ["MEDIA", "Som"], ["Camera", "Câmera"], ["Image", "Câmera"], ["DiskDrive", "Disco"], ["Bluetooth", "Bluetooth"], ["Net", "Rede"]] as const;
  const parts = (s: Seen) => [...new Set(KIND.filter(([c]) => s.classes.includes(c)).map(([, l]) => t(l)))].join(", ");
  const order = (s: Seen) => (s.classes.includes("Mouse") ? 0 : s.classes.includes("Keyboard") ? 1 : s.hid.length ? 2 : 3);
  const rows = $derived([...(list ?? [])].sort((a, b) => order(a) - order(b)));

  async function look() {
    try { list = await app.api.call<Seen[]>("diag.seen"); error = ""; } catch (e) { error = t(text(e)); }
  }
  // A lista acompanha o que entra e sai do computador.
  $effect(() => { void app.devices; void look(); });
  async function show(s: Seen, on: boolean) {
    try { await app.api.call("devices.patch", { device: s.device, patch: { show: on ? true : null } }); await look(); } catch (e) { error = t(text(e)); }
  }
  const report = () => [`CHICO HUB ${app.version}`, ...rows.map((s) => [s.usb ?? "-", s.name || "-", s.classes.join("+"), s.hid.join(" ") || "-", s.bluetooth ? "bluetooth" : "usb", s.internal ? "interno" : "externo", s.state, s.problem ? `problema ${s.problem}` : "", s.usb && s.usb === moving ? "EM USO" : ""].filter(Boolean).join(" | "))].join("\n");
  async function copy() {
    const v = report();
    try { await navigator.clipboard.writeText(v); } catch {
      const a = document.createElement("textarea");
      a.value = v; document.body.append(a); a.select(); document.execCommand("copy"); a.remove();
    }
    copied = true;
    setTimeout(() => (copied = false), 2000);
  }
</script>

<article class="card">
  <div class="top"><div><h2>{t("Tudo que o Windows enxerga")}</h2><p class="dim">{t("Mexa o mouse: o item que ele usa acende na lista. Se estiver fora do Início, toque em Mostrar no Início.")}</p></div>
    <button class="btn" disabled={!rows.length} onclick={copy}>{t(copied ? "Copiado" : "Copiar lista")}</button></div>
  {#if error}<p class="warn" role="alert">{error}</p>{/if}
  <ul>{#each rows as s (s.instance)}
    <li class:now={!!moving && s.usb === moving}>
      <div class="who"><strong>{s.name || t("Sem nome")}</strong><span class="dim num">{[s.usb, parts(s), s.internal ? t("Marcado como parte do computador") : ""].filter(Boolean).join(" · ")}</span></div>
      {#if s.state === "hidden"}<button class="btn" onclick={() => show(s, true)}>{t("Mostrar no Início")}</button>
      {:else if s.byHand}<button class="btn quiet" onclick={() => show(s, false)}>{t("Tirar do Início")}</button>
      {:else}<span class="dim state">{t(s.state === "shown" ? "Está no Início" : "Não é periférico")}</span>{/if}
    </li>
  {:else}{#if list}<li><span class="dim">{t("Nenhum aparelho USB ou Bluetooth encontrado.")}</span></li>{/if}{/each}</ul>
  <p class="dim">{t("A lista copiada tem só nomes e números de modelo, sem número de série.")}</p>
</article>

<style>
  .card { display: grid; gap: 16px; align-content: start; }
  .top { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: start; gap: 12px 24px; }
  .top > div { flex: 1 1 320px; display: grid; gap: 6px; }
  ul { display: grid; gap: 8px; }
  li { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; min-height: 58px; padding: 9px 14px; border-radius: 11px; box-shadow: inset 0 0 0 1px var(--line); transition: box-shadow 0.16s, background 0.16s; }
  li.now { box-shadow: inset 0 0 0 1.5px var(--accent-text); background: color-mix(in srgb, var(--accent) 12%, transparent); }
  .who { display: grid; gap: 2px; min-width: 0; flex: 1 1 240px; }
  .who > * { overflow-wrap: anywhere; }
  .state, .who .dim { font-size: 14px; }
</style>
