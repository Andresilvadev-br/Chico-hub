import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Api } from "./api.ts";
import type { Levels } from "./types.ts";

/** Toda chamada passa pelo despachante único do motor em Rust. */
const call = <T>(cmd: string, args: object = {}) => invoke<T>("call", { cmd, args });

export function tauri(): Api {
  return {
    snapshot: () => call("app.snapshot"),
    controls: (device) => call("devices.controls", { device }),
    apply: (device, values) => call("devices.apply", { device, values }),
    patchDevice: (device, patch) => call("devices.patch", { device, patch }),
    setProfile: (id) => call("profiles.activate", { id }),
    audio: () => call("audio.state"),
    setAudio: (state) => call("audio.set", { state }),
    onLevels(f) {
      const off = listen<Levels>("audio-levels", (e) => f(e.payload));
      void call("audio.levels", { on: true });
      return () => {
        void off.then((o) => o());
        void call("audio.levels", { on: false });
      };
    },
  };
}
