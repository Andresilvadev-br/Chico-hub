export type Kind =
  | "mouse" | "keyboard" | "headset" | "headphones" | "microphone" | "controller" | "webcam"
  | "monitor" | "mousepad" | "audio_interface" | "receiver" | "other";
export type Connection = "usb" | "wireless" | "bluetooth" | "display" | "internal" | "unknown";
export type Finish = "graphite" | "white" | "pink" | "lilac" | "blue" | "green" | "red" | "yellow" | "black" | "default";

export interface Battery { percent: number | null; charging: boolean; at: number; from_voltage?: boolean }
export interface Device {
  id: string;
  kind: Kind;
  vendor: string;
  model: string;
  nickname: string | null;
  connection: Connection;
  connected: boolean;
  battery: Battery | null;
  level: "green" | "yellow" | "blue" | "gray";
  /** Grupos de controles que o driver expõe para este aparelho. */
  groups: Group[];
  note: string | null;
  /** Só aparência: escolhas do usuário para a ilustração. */
  finish: Finish;
  layout?: "60" | "tkl" | "full";
  identification: "device" | "catalog" | "system" | "user" | "ambiguous";
  candidates: string[];
  vid: number | null;
  pid: number | null;
  serial: string | null;
  firmware: string | null;
  /** Como o próprio aparelho se apresentou, com o código que manda. */
  announced?: string | null;
  protocol: string | null;
  driver: { description: string | null; provider: string | null; version: string | null; date: string | null; inf: string | null; problem: number };
}

export type Group = "sensor" | "buttons" | "power" | "memory" | "microphone" | "audio" | "lighting" | "screen";
export interface Choice { value: string | number | boolean; label: string }
export interface DpiStage { x: number; y: number; color: string | null }
export interface DpiConfig { active: number; stages: DpiStage[] }

export interface ScreenMode { w: number; h: number; hz: number }

interface Base {
  id: string; label: string; help: string; group: Group;
  access: "read_write" | "read" | "write" | "external" | "unavailable";
  experimental?: boolean; note?: string | null;
  /** Ponto de partida quando o aparelho não deixa ler o valor atual. */
  factory?: unknown;
}
export type Control = Base & (
  | { type: "range"; min: number; max: number; step: number; unit: string; value: number | null }
  | { type: "choice"; options: Choice[]; value: Choice["value"] | null }
  | { type: "toggle"; value: boolean | null }
  | { type: "dpi_stages"; min: number; max: number; step: number; max_stages: number; min_stages: number; xy: boolean; colors: boolean; value: DpiConfig | null }
  | { type: "color"; value: string | null }
  | { type: "display_mode"; sizes: { w: number; h: number; hz: number[] }[]; native: [number, number] | null; value: ScreenMode | null }
);

export interface Endpoint {
  id: string; name: string; kind: Kind; finish: Finish; vendor?: string; model?: string; volume: number; muted: boolean; isDefault: boolean; format: string;
}
export interface Send { output: string; volume: number; muted: boolean }
/** Uma origem de som: microfone ou aplicativo. O primeiro envio é a saída principal. */
export interface Source {
  id: string; name: string; kind: "input" | "app"; color: string; gain: number; muted: boolean; sends: Send[];
}
export interface AudioState { outputs: Endpoint[]; sources: Source[] }
/** Pico por canal, 0–1. */
/** Espectro da saída padrão: 56 faixas de 30 Hz a 18 kHz, 0–1 (−78 a 0 dBFS), e pico por canal. */
export interface Spectrum { bands: number[]; peak: [number, number] }
export type Levels = Record<string, [number, number]>;

export interface Profile {
  id: string; name: string; executables: string[]; priority: number; enabled: boolean;
  devices: Record<string, Record<string, unknown>>; audio: unknown; updated: number;
}
export interface Settings {
  language: "pt-BR"; theme: "dark" | "light"; accent: string; autostart: boolean; start_minimized: boolean; close_to_tray: boolean;
  notifications: { battery: boolean; connection: boolean; downloads: boolean; profiles: boolean };
  motion: number; intro: boolean; quality: "auto" | "eco" | "balanced" | "high" | "ultra"; eco: boolean; battery_alerts: number[]; check_updates: boolean; auto_profiles: boolean;
}
export interface Snapshot { devices: Device[]; profiles: Profile[]; activeProfile: string; settings: Settings; version: string; scanned: boolean; /** Primeira janela desde que o programa abriu. */ fresh?: boolean }

export interface Transfer {
  state: "downloading" | "verifying" | "ready" | "installing" | "done" | "failed";
  received: number; total: number | null; signer: string | null; error: string | null; reboot: boolean;
}
export interface Software {
  id: string; name: string; vendor: string; kind: "app" | "driver" | "firmware" | "web"; page: string; notice: string | null;
  installed: { version: string; publisher: string } | null; launchable: boolean; running: boolean;
  download: { version: string; format: string } | null; update: boolean; devices: string[]; transfer: Transfer | null;
}
export interface BatterySample { at: number; percent: number; charging: boolean }
export interface BatteryView {
  device: string; history: BatterySample[];
  analysis: { drain_per_hour: number | null; hours_left: number | null; observed_hours: number; observed_drop: number; confidence: number };
}
export interface CatalogEntry { vendor: string; model: string; kind: Kind; vid: string; pids: string[]; protocol: string | null; level: Device["level"] }
/** Item do USB ou Bluetooth como o Windows o vê. `hidden`: parece peça do computador e ficou fora do Início. */
export interface Seen { instance: string; name: string; usb: string | null; bluetooth: boolean; internal: boolean; problem: number; classes: string[]; hid: string[]; byHand: boolean; state: "shown" | "hidden" | "other"; device: string | null }
export type DiagEvent = { device: string | null; usb?: string | null } & (
  | { type: "rate"; hz: number; average: number; peak: number; jitter_us: number; samples: number }
  | { type: "button"; button: string; down: boolean }
  | { type: "double_click"; button: string; ms: number }
  | { type: "wheel"; delta: number; horizontal: boolean }
  | { type: "key"; scan: number; down: boolean }
);
export interface Update { version: string; notes: string | null; date: number | null }
export interface Events {
  /** Modo de tela à espera de confirmação; `seconds` nulo encerra a espera. */
  screen: { device: string; seconds: number | null; kept?: boolean };
  snapshot: Snapshot; "audio-changed": null; "audio-spectrum": Spectrum; minimized: boolean; error: { message: string }; diag: DiagEvent; update: Update | null;
  "update-progress": { received: number; total: number | null }; transfer: { id: string; transfer: Transfer | null }; drivers: Software[];
}
