import { type Api, connect } from "./api.ts";
import type { AudioState, Device, Group, Profile } from "./types.ts";

export type Page = { name: "home" } | { name: "audio" } | { name: "device"; id: string; group?: Group };

class App {
  api!: Api;
  ready = $state(false);
  devices = $state<Device[]>([]);
  profiles = $state<Profile[]>([]);
  activeProfile = $state("");
  page = $state<Page>({ name: "home" });
  audio = $state<AudioState>({ outputs: [], sources: [] });

  async start() {
    this.api = await connect();
    const [s, a] = await Promise.all([this.api.snapshot(), this.api.audio()]);
    this.devices = s.devices;
    this.profiles = s.profiles;
    this.activeProfile = s.activeProfile;
    this.audio = a;
    this.ready = true;
  }

  #save = 0;
  /** Agrupa os eventos de arraste: no máximo um envio a cada 30 ms, sempre com o valor final. */
  audioChanged() {
    if (this.#save) return;
    this.#save = window.setTimeout(() => {
      this.#save = 0;
      void this.api.setAudio($state.snapshot(this.audio) as AudioState);
    }, 30);
  }
}
export const app = new App();
export const title = (d: Device) => d.nickname ?? d.model;
