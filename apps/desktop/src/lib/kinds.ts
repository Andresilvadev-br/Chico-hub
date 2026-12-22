import type { Kind } from "./types.ts";

/** Nome de cada tipo de aparelho na interface. */
export const KIND: Record<Kind, string> = { mouse: "Mouse", keyboard: "Teclado", headset: "Headset", headphones: "Fone", microphone: "Microfone", controller: "Controle", webcam: "Webcam", monitor: "Monitor", mousepad: "Mousepad", audio_interface: "Interface de áudio", receiver: "Receptor", other: "Outro" };
