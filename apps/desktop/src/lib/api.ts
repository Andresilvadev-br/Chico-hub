import type { AudioState, Control, Device, Levels, Snapshot } from "./types.ts";

export interface Api {
  snapshot(): Promise<Snapshot>;
  controls(device: string): Promise<Control[]>;
  /** Grava e devolve os controles relidos do aparelho. */
  apply(device: string, values: Record<string, unknown>): Promise<Control[]>;
  patchDevice(device: string, patch: Partial<Pick<Device, "nickname" | "finish">>): Promise<void>;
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
