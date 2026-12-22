import type { AudioState, Control, Device, Events, Levels, Snapshot, Update } from "./types.ts";

export interface Api {
  /** Comando do motor. */
  call<T = null>(cmd: string, args?: object): Promise<T>;
  on<K extends keyof Events>(name: K, f: (v: Events[K]) => void): () => void;
  updateCheck(): Promise<Update | null>;
  /** Baixa, confere, instala e reabre o aplicativo. Só volta em caso de falha. */
  updateInstall(): Promise<void>;
  snapshot(): Promise<Snapshot>;
  controls(device: string): Promise<Control[]>;
  /** Grava e devolve os controles relidos do aparelho. */
  apply(device: string, values: Record<string, unknown>): Promise<Control[]>;
  patchDevice(device: string, patch: Partial<Pick<Device, "nickname" | "finish" | "model" | "kind">>): Promise<void>;
  setProfile(id: string): Promise<void>;
  audio(): Promise<AudioState>;
  setAudio(state: AudioState): Promise<void>;
  onLevels(f: (l: Levels) => void): () => void;
}

/** Os dados de amostra só existem no servidor de desenvolvimento; o build de produção não os contém. */
export const isSample = import.meta.env.DEV;

export async function connect(): Promise<Api> {
  if (import.meta.env.DEV) return (await import("./sample.ts")).sample();
  return (await import("./tauri.ts")).tauri();
}
