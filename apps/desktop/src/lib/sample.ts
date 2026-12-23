/** Dados de amostra para desenvolver a interface sem aparelhos. Nunca entra no build de produção. */
import type { Api } from "./api.ts";
import type { AudioState, BatteryView, CatalogEntry, Control, Device, DiagEvent, Events, Levels, Profile, Settings, Snapshot, Software, Transfer } from "./types.ts";

const dev = (d: Partial<Device> & Pick<Device, "id" | "kind" | "vendor" | "model">): Device => ({
  nickname: null, connection: "usb", connected: true, battery: null, level: "blue", groups: [], note: null, finish: "graphite", identification: "catalog", candidates: [],
  vid: 0x046d, pid: 0xc09b, serial: "SN-EXEMPLO", firmware: "14.2.8", protocol: null,
  driver: { description: null, provider: "Microsoft", version: "10.0.26100.1", date: "2006-06-21", inf: null, problem: 0 }, ...d,
});
const bat = (percent: number, charging = false) => ({ percent, charging, at: Date.now() });

const devices: Device[] = [
  dev({ id: "mouse", kind: "mouse", vendor: "Logitech", model: "PRO X SUPERLIGHT 2", connection: "wireless", battery: bat(76), level: "yellow", groups: ["sensor", "memory"], finish: "pink" }),
  dev({ id: "kb", kind: "keyboard", vendor: "Redragon", model: "K617 Fizz", layout: "60", finish: "default", note: "Teclado reconhecido. A Redragon não publica o protocolo deste modelo, então os ajustes ficam no software oficial." }),
  dev({ id: "hs", kind: "headset", vendor: "HyperX", model: "Cloud II Wireless", connection: "wireless", battery: bat(17), level: "yellow", groups: ["microphone", "power", "audio"], finish: "pink" }),
  dev({ id: "mic", kind: "microphone", vendor: "HyperX", model: "SoloCast", groups: ["audio"], finish: "white" }),
  dev({ id: "kb2", kind: "keyboard", vendor: "Keychron", model: "Q1", layout: "tkl", level: "yellow", groups: ["lighting"], finish: "graphite", protocol: "via" }),
  dev({ id: "mon", kind: "monitor", vendor: "AOC", model: "24G2", connection: "display", groups: ["screen"] }),
  dev({ id: "pad", kind: "controller", vendor: "HyperX", model: "Clutch Gladiate RGB" }),
  dev({ id: "mouse2", kind: "mouse", vendor: "VXE", model: "MAD R", connection: "wireless", battery: bat(100, true) }),
];

const hz = (l: number[]) => l.map((v) => ({ value: v, label: `${v} Hz` }));
const controls: Record<string, Control[]> = {
  mouse: [
    {
      id: "dpi", group: "sensor", label: "DPI", access: "read_write", type: "dpi_stages", min: 100, max: 32000, step: 50, max_stages: 5, min_stages: 1, xy: false, colors: true,
      help: "Sensibilidade gravada no sensor do mouse. É diferente da velocidade do ponteiro do Windows.",
      value: { active: 1, stages: [{ x: 400, y: 400, color: "#ff5a4f" }, { x: 800, y: 800, color: "#2f6bff" }, { x: 1600, y: 1600, color: "#46c98b" }, { x: 3200, y: 3200, color: "#ffb14a" }] },
    },
    { id: "polling_rate", group: "sensor", label: "Taxa de resposta", access: "read_write", type: "choice", options: hz([125, 250, 500, 1000, 2000, 4000, 8000]), value: 1000, help: "Quantas vezes por segundo o mouse envia a posição. Valores altos gastam mais bateria e CPU." },
    { id: "lod", group: "sensor", label: "Distância de levantamento", access: "read_write", type: "choice", options: [{ value: 0, label: "Baixa" }, { value: 1, label: "Média" }, { value: 2, label: "Alta" }], value: 0, help: "Altura em que o sensor para de ler quando você levanta o mouse." },
    { id: "onboard", group: "memory", label: "Memória interna", access: "read_write", type: "toggle", value: false, help: "Ligada, o mouse usa os perfis gravados nele e ignora os ajustes do computador." },
  ],
  hs: [
    { id: "sidetone", group: "microphone", label: "Retorno do microfone", access: "read_write", type: "range", min: 0, max: 100, step: 1, unit: "%", value: 35, help: "Quanto da sua própria voz você ouve no headset." },
    { id: "sleep", group: "power", label: "Desligamento automático", access: "read_write", type: "choice", options: [10, 20, 30].map((v) => ({ value: v, label: `${v} min` })), value: 20, help: "Tempo sem uso até o headset desligar para poupar bateria." },
  ],
  mon: [
    { id: "mode", group: "screen", label: "Resolução e taxa de atualização", access: "read_write", type: "display_mode", native: [1920, 1080], value: { w: 1920, h: 1080, hz: 60 }, help: "Só aparecem os modos que a placa de vídeo e o monitor aceitam.",
      sizes: [{ w: 1920, h: 1080, hz: [144, 120, 100, 75, 60] }, { w: 1680, h: 1050, hz: [60] }, { w: 1440, h: 1080, hz: [144, 60] }, { w: 1280, h: 1024, hz: [75, 60] }, { w: 1280, h: 960, hz: [144, 60] }, { w: 1280, h: 720, hz: [120, 60] }, { w: 1024, h: 768, hz: [75, 60] }] },
    { id: "rotation", group: "screen", label: "Orientação", access: "read_write", type: "choice", options: ["Paisagem", "Retrato", "Paisagem invertida", "Retrato invertido"].map((label, value) => ({ value, label })), value: 0, help: "" },
    { id: "hdr", group: "screen", label: "HDR", access: "read_write", type: "toggle", value: false, help: "Liga o HDR do Windows nesta tela." },
    { id: "primary", group: "screen", label: "Tela principal", access: "read", type: "toggle", value: true, help: "Onde ficam a barra de tarefas e os programas recém-abertos." },
    { id: "brightness", group: "screen", label: "Brilho", access: "read_write", type: "range", min: 0, max: 100, step: 1, unit: "%", value: 62, help: "Brilho do próprio monitor, ajustado por DDC/CI." },
    { id: "contrast", group: "screen", label: "Contraste", access: "read_write", type: "range", min: 0, max: 100, step: 1, unit: "%", value: 50, help: "Contraste do próprio monitor, ajustado por DDC/CI." },
    { id: "preset", group: "screen", label: "Temperatura de cor", access: "read_write", type: "choice", options: [{ value: 1, label: "sRGB" }, { value: 5, label: "6500 K" }, { value: 8, label: "9300 K" }, { value: 11, label: "Usuário 1" }], value: 5, help: "Predefinições de cor do próprio monitor." },
    { id: "input", group: "screen", label: "Entrada de vídeo", access: "read_write", type: "choice", options: [{ value: 15, label: "DisplayPort" }, { value: 17, label: "HDMI" }, { value: 18, label: "HDMI 2" }], value: 15, help: "Ao trocar, a imagem deste computador sai da tela até você voltar à entrada atual." },
  ],
};

// Mouse que não deixa ler o que tem gravado: tudo parte do valor de fábrica.
const w = (id: string, group: Control["group"], label: string, help: string, rest: object) => ({ id, group, label, help, access: "write", value: null, ...rest }) as Control;
const m900: Control[] = [
  w("dpi", "sensor", "DPI", "Sensibilidade gravada no sensor do mouse.", { type: "dpi_stages", min: 50, max: 26000, step: 50, max_stages: 8, min_stages: 1, xy: false, colors: true, factory: { active: 1, stages: [[400, "#ff0000"], [800, "#00ff00"], [1200, "#0000ff"], [1600, "#ff00ff"], [3200, "#ffff00"], [5000, "#ffffff"]].map(([x, color]) => ({ x, y: x, color })) } }),
  w("sensor_mode", "sensor", "Modo do sensor", "Jogo mantém o sensor no máximo e gasta mais bateria. Economia faz a carga durar mais.", { type: "choice", options: [{ value: "high", label: "Alto desempenho" }, { value: "low", label: "Economia" }, { value: "gaming", label: "Jogo" }], factory: "gaming" }),
  w("polling_rate", "sensor", "Taxa de resposta sem fio", "Quantas vezes por segundo o mouse envia a posição.", { type: "choice", options: hz([125, 250, 500, 1000, 2000, 4000, 8000]), factory: 8000, note: "Acima de 1000 Hz só com o receptor de 8000 Hz e o modo Jogo." }),
  w("cable_rate", "sensor", "Taxa de resposta no cabo", "Quantas vezes por segundo o mouse envia a posição.", { type: "choice", options: hz([125, 250, 500, 1000]), factory: 1000, note: "Vale também para o receptor de 1000 Hz." }),
  w("lod", "sensor", "Distância de levantamento", "Altura em que o sensor para de ler ao levantar o mouse.", { type: "choice", options: [{ value: 1, label: "1 mm" }, { value: 2, label: "2 mm" }], factory: 1 }),
  w("motion_sync", "sensor", "Motion Sync", "Sincroniza a leitura do sensor com o envio USB.", { type: "toggle", factory: true }),
  w("ripple", "sensor", "Ripple Control", "Suaviza tremores do sensor em DPI alto.", { type: "toggle", factory: true }),
  w("angle_snap", "sensor", "Correção de ângulo", "Corrige movimentos quase retos.", { type: "toggle", factory: false }),
  w("debounce", "buttons", "Tempo de debounce", "Tempo que o mouse espera antes de aceitar outro clique.", { type: "range", min: 1, max: 50, step: 1, unit: "ms", factory: 3 }),
  w("rest", "power", "Primeiro repouso", "Tempo parado até o primeiro nível de repouso, antes da suspensão.", { type: "range", min: 30, max: 1800, step: 30, unit: "s", factory: 60 }),
  w("sleep", "power", "Suspensão", "Tempo parado até o dispositivo dormir para poupar bateria.", { type: "range", min: 1, max: 60, step: 1, unit: "min", factory: 10 }),
];

let audio: AudioState = {
  outputs: [
    { id: "o-hs", name: "Cloud II Wireless", kind: "headset", vendor: "HyperX", model: "Cloud II Wireless", finish: "default", volume: 72, muted: false, isDefault: true, format: "48 kHz, 16 bits" },
    { id: "o-live", name: "PRO X 2 LIGHTSPEED", kind: "headset", vendor: "Logitech", model: "PRO X 2 LIGHTSPEED", finish: "graphite", volume: 100, muted: false, isDefault: false, format: "48 kHz, 24 bits" },
    { id: "o-mon", name: "24G2", kind: "monitor", finish: "graphite", volume: 40, muted: false, isDefault: false, format: "48 kHz, 24 bits" },
  ],
  sources: [
    { id: "mic", name: "SoloCast", kind: "input", color: "#e9ecf1", gain: 80, muted: false, sends: [{ output: "o-live", volume: 90, muted: false }] },
    { id: "game", name: "Counter-Strike 2", kind: "app", color: "#e8a33d", gain: 100, muted: false, sends: [{ output: "o-hs", volume: 68, muted: false }, { output: "o-live", volume: 44, muted: false }] },
    { id: "discord", name: "Discord", kind: "app", color: "#6875f5", gain: 100, muted: false, sends: [{ output: "o-hs", volume: 85, muted: false }] },
    { id: "music", name: "Spotify", kind: "app", color: "#3ecf72", gain: 100, muted: false, sends: [{ output: "o-hs", volume: 30, muted: false }, { output: "o-live", volume: 22, muted: true }] },
    { id: "browser", name: "Google Chrome", kind: "app", color: "#d9574a", gain: 100, muted: true, sends: [{ output: "o-mon", volume: 55, muted: false }] },
  ],
};

const wait = (ms: number) => new Promise((r) => setTimeout(r, ms));

controls.kb2 = [
  { id: "brightness", group: "lighting", label: "Brilho", access: "read_write", type: "range", min: 0, max: 255, step: 1, unit: "", value: 200, help: "Intensidade das luzes do teclado." },
  { id: "speed", group: "lighting", label: "Velocidade", access: "read_write", type: "range", min: 0, max: 255, step: 1, unit: "", value: 120, help: "Velocidade da animação das luzes." },
  { id: "color", group: "lighting", label: "Cor", access: "read_write", type: "color", value: "#2f6bff", help: "Cor base usada pelo efeito gravado no teclado." },
];
const prof = (id: string, name: string, p: Partial<Profile> = {}): Profile => ({ id, name, executables: [], priority: 0, enabled: true, devices: {}, audio: null, updated: 0, ...p });
const settings: Settings = {
  language: "pt-BR", theme: "dark", accent: "#2f6bff", autostart: true, start_minimized: true, close_to_tray: true,
  notifications: { battery: true, connection: false, downloads: true, profiles: false }, motion: 1, intro: true, quality: "auto", eco: false, battery_alerts: [20, 10], check_updates: true, auto_profiles: true,
};
const soft = (s: Partial<Software> & Pick<Software, "id" | "name" | "vendor">): Software => ({ kind: "app", page: "https://example.com", notice: null, installed: null, launchable: false, running: false, download: null, update: false, devices: [], transfer: null, ...s });
const software: Software[] = [
  soft({ id: "ghub", name: "Logitech G HUB", vendor: "Logitech", installed: { version: "2025.4.1", publisher: "Logitech" }, launchable: true, running: true, download: { version: "2026.8.1032159", format: "exe" }, update: true, devices: ["PRO X SUPERLIGHT 2"] }),
  soft({ id: "ng", name: "HyperX NGENUITY", vendor: "HyperX", devices: ["Cloud II Wireless", "SoloCast", "Clutch Gladiate RGB"] }),
  soft({ id: "as", name: "Attack Shark", vendor: "Attack Shark", notice: 'A fabricante publicou um aviso de segurança sobre arquivos infectados no pacote do G3PRO. Confira https://attackshark.com/pages/security-update e só execute instaladores cuja descrição seja "ATTACK SHARK Software Setup".' }),
  soft({ id: "syn", name: "Razer Synapse 4", vendor: "Razer", download: { version: "2.6.0.890", format: "exe" } }),
  soft({ id: "gg", name: "SteelSeries GG", vendor: "SteelSeries", download: { version: "125.0.0", format: "exe" } }),
];
function history(): BatteryView[] {
  const now = Date.now();
  const line = (from: number, rate: number) => Array.from({ length: 500 }, (_, i) => ({ at: now - (500 - i) * 1_200_000, percent: Math.max(4, Math.round(from - ((i * rate) % 80))), charging: false })).filter((_, i) => i % 72 < 40);
  return [
    { device: "mouse", history: [...line(96, 0.31), { at: now, percent: 76, charging: false }], analysis: { drain_per_hour: 0.9, hours_left: 84, observed_hours: 60, observed_drop: 54, confidence: 1 } },
    { device: "hs", history: [...line(88, 0.52), { at: now, percent: 17, charging: false }], analysis: { drain_per_hour: 3.4, hours_left: 5, observed_hours: 60, observed_drop: 54, confidence: 1 } },
    { device: "mouse2", history: [], analysis: { drain_per_hour: null, hours_left: null, observed_hours: 0, observed_drop: 0, confidence: 0 } },
  ];
}

export function sample(): Api {
  const snap: Snapshot = {
    devices, activeProfile: "global", settings, version: "0.3.0", scanned: true,
    profiles: [prof("global", "Global", { devices: { mouse: { dpi: 1, polling_rate: 1 }, hs: { sidetone: 1 } }, audio: [] }), prof("cs2", "Counter-Strike 2", { executables: ["cs2.exe"], priority: 5 }), prof("work", "Trabalho")],
  };
  const q = new URLSearchParams(location.search);
  if (q.has("vazio")) snap.devices = [];
  if (q.has("abertura")) snap.fresh = true;
  const n = Number(q.get("n"));
  if (n) snap.devices = n <= devices.length ? devices.slice(0, n) : Array.from({ length: n }, (_, i) => ({ ...devices[i % devices.length]!, id: `d${i}` }));
  // ?aparelho=marca|modelo|tipo|formato|cor abre só esse aparelho, para conferir um modelo específico.
  const one = q.get("aparelho")?.split("|");
  if (one) snap.devices = [dev({ id: one[2] === "keyboard" ? "kb" : "mouse", vendor: one[0]!, model: one[1]!, kind: one[2] as Device["kind"], layout: (one[3] || undefined) as Device["layout"], finish: (one[4] || "black") as Device["finish"], groups: one[2] === "mouse" && !q.has("sistema") ? ["sensor", "memory"] : [], ...(q.has("sistema") ? { identification: "system" as const, vid: 0x1234, pid: 1 } : {}) })];
  if (one?.[1] === "M900 Pro") { controls.mouse = m900; Object.assign(snap.devices[0]!, { groups: ["sensor", "buttons", "power"], announced: "M900 Pro 8K (código 3F)" }); }
  if (q.has("nivel")) Object.assign(settings, { quality: q.get("nivel") });
  const before = new Map<string, Pick<Device, "vendor" | "model" | "identification">>();
  const subs = new Map<string, Set<(v: never) => void>>();
  const send = <K extends keyof Events>(k: K, v: Events[K]) => subs.get(k)?.forEach((f) => f(v as never));
  const push = () => send("snapshot", structuredClone(snap));
  const pace = (s: Software, transfer: Transfer | null) => { s.transfer = transfer; send("transfer", { id: s.id, transfer: structuredClone(transfer) }); };
  const base: Transfer = { state: "downloading", received: 0, total: 48e6, signer: null, error: null, reboot: false };
  // Só no servidor de desenvolvimento: o navegador faz as vezes do Raw Input.
  let inputs = new AbortController();
  const diag = (e: DiagEvent) => send("diag", e);
  const scan: Record<string, number> = { KeyQ: 0x10, KeyW: 0x11, KeyA: 0x1e, KeyS: 0x1f, KeyD: 0x20, Space: 0x39 };
  let back: ((keep: boolean) => void) | undefined;
  let timer = 0;
  const run: Record<string, (a: never) => unknown> = {
    "screen.keep": () => back?.(true),
    "screen.back": () => back?.(false),
    "settings.set": ({ patch }: { patch: Partial<Settings> }) => { Object.assign(snap.settings, patch); push(); },
    "profiles.activate": ({ id }: { id: string }) => { snap.activeProfile = id; push(); },
    "profiles.save": ({ profile: p }: { profile: Partial<Profile> }) => {
      const id = p.id ?? `p${Date.now()}`;
      snap.profiles = [...snap.profiles.filter((x) => x.id !== id), prof(id, p.name!, { ...snap.profiles.find((x) => x.id === id), ...p })];
      push();
      return id;
    },
    "profiles.delete": ({ id }: { id: string }) => { snap.profiles = snap.profiles.filter((p) => p.id !== id); push(); },
    // Sem Windows não há executável para ler: `/amostra/<id>` existe só quando alguém o serve.
    "audio.icon": async ({ id }: { id: string }) => {
      const r = await fetch(`/amostra/${id}`);
      return r.headers.get("content-type")?.startsWith("image/") ? URL.createObjectURL(await r.blob()) : null;
    },
    "battery.overview": history,
    "drivers.list": () => structuredClone(software),
    "drivers.download": async ({ id }: { id: string }) => {
      const s = software.find((x) => x.id === id)!;
      for (let i = 1; i <= 6; i++) { pace(s, { ...base, received: i * 8e6 }); await wait(150); }
      pace(s, { ...base, state: "verifying" });
      await wait(300);
      pace(s, { ...base, state: "ready", signer: "Logitech Inc" });
    },
    "drivers.install": ({ id }: { id: string }) => pace(software.find((x) => x.id === id)!, { ...base, state: "done" }),
    "compat.catalog": async () => {
      const all = (await import("../../../../catalog/devices.json")).default as unknown as (CatalogEntry & { name: string; protocol?: { family: string } })[];
      return all.map((d) => ({ vendor: d.vendor[0]!.toUpperCase() + d.vendor.slice(1), model: d.name, kind: d.kind ?? "other", vid: d.vid, pids: d.pids, protocol: d.protocol?.family ?? null, level: d.protocol ? "yellow" : "blue" }));
    },
    "diag.seen": () => [
      { instance: "1", name: "2.4G Wireless Receiver", usb: "1D57:FA60", bluetooth: false, internal: true, problem: 0, classes: ["HIDClass", "Keyboard", "Mouse", "USB"], hid: ["0001/0002", "0001/0006", "000A/0000"], byHand: false, state: "shown", device: "mouse" },
      { instance: "2", name: "Integrated Keyboard", usb: "048D:C966", bluetooth: false, internal: true, problem: 0, classes: ["HIDClass", "Keyboard", "USB"], hid: ["0001/0006"], byHand: false, state: "hidden", device: "x" },
      { instance: "3", name: "Integrated Camera", usb: "04F2:B7B6", bluetooth: false, internal: true, problem: 0, classes: ["Camera", "USB"], hid: [], byHand: true, state: "shown", device: "y" },
      { instance: "4", name: "", usb: "8087:0033", bluetooth: false, internal: true, problem: 0, classes: ["Bluetooth", "USB"], hid: [], byHand: false, state: "other", device: null },
    ],
    "diag.input": ({ on }: { on: boolean }) => {
      inputs.abort();
      if (!on) return;
      inputs = new AbortController();
      const o = { signal: inputs.signal };
      const bt = ["left", "middle", "right"];
      addEventListener("pointerdown", (e) => diag({ type: "button", device: "mouse", button: bt[e.button] ?? "back", down: true }), o);
      addEventListener("pointerup", (e) => diag({ type: "button", device: "mouse", button: bt[e.button] ?? "back", down: false }), o);
      addEventListener("pointermove", () => diag({ type: "rate", device: "mouse", usb: "1D57:FA60", hz: 998, average: 994, peak: 1003, jitter_us: 41, samples: 900 }), o);
      for (const n of ["keydown", "keyup"] as const) addEventListener(n, (e) => { if (scan[e.code]) diag({ type: "key", device: "kb", scan: scan[e.code]!, down: n === "keydown" }); }, o);
    },
  };
  // Botões de teste: o periférico entra e sai como no Windows.
  Object.assign(window, {
    amostra: {
      ligar: (id: string, on: boolean) => { const d = snap.devices.find((x) => x.id === id); if (d) d.connected = on; push(); },
      tirar: (id: string) => { snap.devices = snap.devices.filter((d) => d.id !== id); push(); },
      por: (id: string) => { const d = devices.find((x) => x.id === id); if (d) snap.devices = [...snap.devices, d]; push(); },
      perfil: (id: string) => { snap.activeProfile = id; push(); },
      minimizar: (m: boolean) => send("minimized", m),
      bateria: (id: string, p: number, c: boolean) => { const d = snap.devices.find((x) => x.id === id); if (d) d.battery = bat(p, c); push(); },
    },
  });
  return {
    async call<T>(cmd: string, args: object = {}) { return (await run[cmd]?.(args as never)) as T; },
    on(k, f) {
      if (!subs.has(k)) subs.set(k, new Set());
      subs.get(k)!.add(f as never);
      if (k === "update" && q.has("atualizar")) setTimeout(() => send("update", { version: "0.3.0", notes: "Exemplo de notas da versão.", date: null }), 50);
      return () => subs.get(k)!.delete(f as never);
    },
    updateCheck: async () => null,
    async updateInstall() { for (let i = 1; i < 9; i++) { send("update-progress", { received: i * 1e6, total: 9e6 }); await wait(120); } throw new Error("dados de amostra"); },
    snapshot: async () => structuredClone(snap),
    controls: async (d) => structuredClone(controls[d] ?? []),
    async apply(d, values) {
      await wait(350);
      if ("mode" in values || "rotation" in values) {
        const old = structuredClone((controls[d] ?? []).filter((c) => c.id === "mode" || c.id === "rotation"));
        back = (keep) => { clearTimeout(timer); if (!keep) for (const o of old) controls[d]!.find((c) => c.id === o.id)!.value = o.value as never; send("screen", { device: d, seconds: null, kept: keep }); };
        send("screen", { device: d, seconds: 15 });
        clearTimeout(timer);
        timer = window.setTimeout(() => back?.(false), 15_000);
      }
      for (const c of controls[d] ?? []) if (c.id in values) c.value = values[c.id] as never;
      return structuredClone(controls[d] ?? []);
    },
    async patchDevice(d, p) {
      const x = snap.devices.find((x) => x.id === d)!, was = before.get(d) ?? { vendor: x.vendor, model: x.model, identification: x.identification };
      before.set(d, was);
      const { model, ...rest } = p;
      Object.assign(x, rest);
      if ("model" in p) {
        const brand = x.candidates.length ? null : /^(Attack Shark|\S+) (.+)$/.exec(model ?? "");
        Object.assign(x, was, model ? { identification: "user", ...(brand ? { vendor: brand[1], model: brand[2] } : { model }) } : {});
      }
      push();
    },
    async setProfile(id) { snap.activeProfile = id; },
    audio: async () => structuredClone(audio),
    async setAudio(s) { audio = structuredClone(s); },
    onLevels(f) {
      const t0 = performance.now();
      const tick = () => {
        const t = (performance.now() - t0) / 1000 + 3;
        const l: Levels = {};
        for (const [i, s] of audio.sources.entries()) {
          const beat = Math.abs(Math.sin(t * (1.3 + i * 0.7) + i)) * 0.55 + Math.abs(Math.sin(t * (5 + i))) * 0.3;
          const v = s.muted ? 0 : Math.min(1, beat * (s.gain / 100) + 0.05);
          l[s.id] = [v, Math.min(1, v * (0.85 + 0.15 * Math.sin(t * 9 + i)))];
        }
        for (const o of audio.outputs) {
          let v = 0;
          for (const s of audio.sources) for (const x of s.sends) if (x.output === o.id && !x.muted) v = Math.max(v, l[s.id]![0] * (x.volume / 100));
          l[o.id] = o.muted ? [0, 0] : [v * (o.volume / 100), v * 0.93 * (o.volume / 100)];
        }
        f(l);
        // Sinal de exemplo com a mesma forma do analisador em Rust.
        const bands = Array.from({ length: 56 }, (_, i) => Math.max(0, 0.72 - i * 0.007 + 0.16 * Math.sin(t * (2 + i * 0.13) + i) + 0.1 * Math.sin(t * 7 + i * 1.7)));
        send("audio-spectrum", { bands, peak: [Math.min(1, 0.62 + 0.4 * Math.abs(Math.sin(t * 2.1))), 0.55 + 0.3 * Math.abs(Math.sin(t * 2.6))] });
      };
      tick();
      const h = setInterval(tick, 40);
      return () => clearInterval(h);
    },
  };
}
