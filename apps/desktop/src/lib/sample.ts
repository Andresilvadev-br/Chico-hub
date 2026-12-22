/** Dados de amostra para desenvolver a interface sem aparelhos. Nunca entra no build de produção. */
import type { Api } from "./api.ts";
import type { AudioState, Control, Device, Levels, Snapshot } from "./types.ts";

const dev = (d: Partial<Device> & Pick<Device, "id" | "kind" | "vendor" | "model">): Device => ({
  nickname: null, connection: "usb", connected: true, battery: null, level: "blue", groups: [], note: null, finish: "graphite", ...d,
});
const bat = (percent: number, charging = false) => ({ percent, charging, at: Date.now() });

const devices: Device[] = [
  dev({ id: "mouse", kind: "mouse", vendor: "Logitech", model: "PRO X SUPERLIGHT 2", connection: "wireless", battery: bat(76), level: "yellow", groups: ["sensor", "memory"], finish: "pink" }),
  dev({ id: "kb", kind: "keyboard", vendor: "Redragon", model: "K617 Fizz", layout: "60", finish: "default", note: "Teclado reconhecido. A Redragon não publica o protocolo deste modelo, então os ajustes ficam no software oficial." }),
  dev({ id: "hs", kind: "headset", vendor: "HyperX", model: "Cloud II Wireless", connection: "wireless", battery: bat(17), level: "yellow", groups: ["microphone", "power", "audio"], finish: "pink" }),
  dev({ id: "mic", kind: "microphone", vendor: "HyperX", model: "SoloCast", groups: ["audio"], finish: "white" }),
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
    { id: "brightness", group: "screen", label: "Brilho", access: "read_write", type: "range", min: 0, max: 100, step: 1, unit: "%", value: 62, help: "Brilho do próprio monitor, ajustado por DDC/CI." },
    { id: "contrast", group: "screen", label: "Contraste", access: "read_write", type: "range", min: 0, max: 100, step: 1, unit: "%", value: 50, help: "Contraste do próprio monitor, ajustado por DDC/CI." },
  ],
};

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

export function sample(): Api {
  const snap: Snapshot = {
    devices, activeProfile: "global",
    profiles: [{ id: "global", name: "Global" }, { id: "cs2", name: "Counter-Strike 2" }, { id: "work", name: "Trabalho" }],
  };
  return {
    snapshot: async () => structuredClone(snap),
    controls: async (d) => structuredClone(controls[d] ?? []),
    async apply(d, values) {
      await wait(350);
      for (const c of controls[d] ?? []) if (c.id in values) c.value = values[c.id] as never;
      return structuredClone(controls[d] ?? []);
    },
    async patchDevice(d, p) { Object.assign(snap.devices.find((x) => x.id === d)!, p); },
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
      };
      tick();
      const h = setInterval(tick, 40);
      return () => clearInterval(h);
    },
  };
}
