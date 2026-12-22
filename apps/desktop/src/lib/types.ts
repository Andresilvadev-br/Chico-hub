export type Kind =
  | "mouse" | "keyboard" | "headset" | "headphones" | "microphone" | "controller" | "webcam"
  | "monitor" | "mousepad" | "audio_interface" | "receiver" | "other";
export type Connection = "usb" | "wireless" | "bluetooth" | "display" | "internal" | "unknown";
export type Finish = "graphite" | "white" | "pink" | "lilac" | "blue" | "green" | "red" | "yellow" | "black" | "default";

export interface Battery { percent: number | null; charging: boolean; at: number }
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
}

export type Group = "sensor" | "buttons" | "power" | "memory" | "microphone" | "audio" | "lighting" | "screen";
export interface Choice { value: string | number | boolean; label: string }
export interface DpiStage { x: number; y: number; color: string | null }
export interface DpiConfig { active: number; stages: DpiStage[] }

interface Base {
  id: string; label: string; help: string; group: Group;
  access: "read_write" | "read" | "write" | "external" | "unavailable";
  experimental?: boolean; note?: string | null;
}
export type Control = Base & (
  | { type: "range"; min: number; max: number; step: number; unit: string; value: number | null }
  | { type: "choice"; options: Choice[]; value: Choice["value"] | null }
  | { type: "toggle"; value: boolean | null }
  | { type: "dpi_stages"; min: number; max: number; step: number; max_stages: number; min_stages: number; xy: boolean; colors: boolean; value: DpiConfig }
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
export type Levels = Record<string, [number, number]>;

export interface Profile { id: string; name: string }
export interface Snapshot { devices: Device[]; profiles: Profile[]; activeProfile: string }
