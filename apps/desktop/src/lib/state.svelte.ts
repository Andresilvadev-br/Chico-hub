import { configureEngine } from "@ultra-motion-x/web";
import { type Api, connect } from "./api.ts";
import { setLocale, t } from "./i18n.svelte.ts";
import type { AudioState, Device, Group, Profile, Settings, Snapshot, Update } from "./types.ts";

export type PageName = "home" | "drivers" | "audio" | "lighting" | "battery" | "diag" | "profiles" | "compat" | "settings";
export type Page = { name: PageName } | { name: "device"; id: string; group?: Group };

class App {
  api!: Api;
  ready = $state(false);
  /** Falso até a primeira leitura do Windows terminar. */
  scanned = $state(false);
  devices = $state<Device[]>([]);
  profiles = $state<Profile[]>([]);
  activeProfile = $state("");
  settings = $state<Settings>()!;
  version = $state("");
  page = $state<Page>({ name: "home" });
  audio = $state<AudioState>({ outputs: [], sources: [] });
  audioError = $state("");
  update = $state<Update | null>(null);
  progress = $state<{ received: number; total: number | null } | null>(null);
  toast = $state<{ text: string; bad: boolean } | null>(null);

  async start() {
    this.api = await connect();
    this.api.on("snapshot", (s) => this.take(s));
    this.api.on("audio-changed", () => void this.loadAudio());
    this.api.on("error", (e) => this.say(e.message, true));
    this.api.on("update", (u) => (this.update = u));
    this.api.on("update-progress", (p) => (this.progress = p));
    this.take(await this.api.snapshot());
    this.ready = true;
    void this.loadAudio();
  }
  take(s: Snapshot) {
    this.devices = s.devices;
    this.profiles = s.profiles;
    this.activeProfile = s.activeProfile;
    this.settings = s.settings;
    this.version = s.version;
    this.scanned = s.scanned;
    const root = document.documentElement;
    root.dataset.theme = s.settings.theme;
    root.style.setProperty("--accent", s.settings.accent);
    root.style.setProperty("--on-accent", light(s.settings.accent) ? "#10131a" : "#fff");
    configureEngine({ reducedMotion: s.settings.motion === 0 ? "always" : "user", powerAware: true });
    root.classList.toggle("still", s.settings.motion === 0);
    setLocale(s.settings.language);
  }
  async loadAudio() {
    if (this.#save) return;
    try {
      this.audio = await this.api.audio();
      this.audioError = "";
    } catch (e) {
      this.audioError = text(e);
    }
  }

  /** Executa e mostra a falha em vez de engoli-la. */
  async run<T>(cmd: string, args?: object, done?: string): Promise<T | undefined> {
    try {
      const r = await this.api.call<T>(cmd, args);
      if (done) this.say(done);
      return r;
    } catch (e) {
      this.say(text(e), true);
    }
  }
  set(patch: Partial<Settings>) {
    return this.run("settings.set", { patch });
  }

  #hide = 0;
  say(s: string, bad = false) {
    clearTimeout(this.#hide);
    this.toast = { text: t(s), bad };
    this.#hide = window.setTimeout(() => (this.toast = null), bad ? 8000 : 4000);
  }

  #save = 0;
  /** Agrupa os eventos de arraste: no máximo um envio a cada 30 ms, sempre com o valor final. */
  audioChanged() {
    if (this.#save) return;
    this.#save = window.setTimeout(async () => {
      this.#save = 0;
      try {
        await this.api.setAudio($state.snapshot(this.audio) as AudioState);
      } catch (e) {
        this.say(text(e), true);
        void this.loadAudio();
      }
    }, 30);
  }
}

function light(hex: string) {
  const [r, g, b] = [1, 3, 5].map((i) => (parseInt(hex.slice(i, i + 2), 16) / 255) ** 2.2);
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b! > 0.36;
}
export const text = (e: unknown) => (e instanceof Error ? e.message : String(e));
export const app = new App();
export const title = (d: Device) => d.nickname ?? t(d.model);
