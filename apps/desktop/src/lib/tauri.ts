import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Api } from "./api.ts";
import type { Levels } from "./types.ts";

/** Toda chamada passa pelo despachante único do motor em Rust. */
const call = <T>(cmd: string, args: object = {}) => invoke<T>("call", { cmd, args });
function on(name: string, f: (v: never) => void) {
  const off = listen(name, (e) => f(e.payload as never));
  return () => void off.then((o) => o());
}

export function tauri(): Api {
  return {
    call,
    on,
    updateCheck: () => invoke("update_check"),
    updateInstall: () => invoke("update_install"),
    snapshot: () => call("app.snapshot"),
    controls: (device) => call("devices.controls", { device }),
    apply: (device, values) => call("devices.apply", { device, values }),
    patchDevice: (device, patch) => call("devices.patch", { device, patch }),
    setProfile: (id) => call("profiles.activate", { id }),
    audio: () => call("audio.state"),
    setAudio: (state) => call("audio.set", { state }),
    onLevels(f) {
      const off = on("audio-levels", f as (l: Levels) => void);
      void call("audio.levels", { on: true });
      return () => {
        off();
        void call("audio.levels", { on: false });
      };
    },
  };
}
