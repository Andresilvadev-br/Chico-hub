/**
 * Fotos oficiais dos aparelhos. O catálogo guarda só os endereços; a imagem vem do site do fabricante
 * para o computador do usuário, é recortada aqui e fica em cache.
 */
import catalog from "../../../../catalog/photos.json";
import type { Device } from "./types.ts";

export interface Variant { color: string; url: string }
interface Entry { vendor: string; names: string[]; page: string; kind?: string; background: string; variants: Variant[] }

const norm = (s: string) => s.toLowerCase().normalize("NFD").replace(/[^a-z0-9]/g, "");
const index = new Map<string, Entry[]>();
/** Fotos com vãos vazados. Vale o tipo do produto fotografado: o Windows pode chamar um headset de microfone. */
const hollow = new Set<string>();
const large = (url: string) => url.replace(/([?&]width=)\d+/, (_, k) => `${k}2400`).replace(/\/w_\d+,c_limit/, "/w_2400,c_limit");
for (const e of catalog.photos as Entry[]) {
  for (const n of e.names) {
    const k = `${norm(e.vendor)}|${norm(n)}`;
    index.set(k, [...(index.get(k) ?? []), e]);
  }
  if (/headset|headphone/.test(e.kind ?? e.page)) for (const v of e.variants) hollow.add(large(v.url));
}

const typed = (e: Entry) => e.kind ?? /headset|mouse|keyboard/.exec(e.page)?.[0];
const INPUT = new Set(["mouse", "keyboard"]);
/** Há nomes repetidos: "PRO X 2" é um mouse e também um headset. O Windows confunde headset com microfone, mas não com mouse. */
const fits = (e: Entry, kind?: string) => {
  const k = typed(e);
  return !k || !kind || (INPUT.has(k) || INPUT.has(kind) ? k === kind : true);
};

/** Só vale nome igual ao do catálogo: foto de modelo parecido seria informação errada. */
export function photosOf(d: Pick<Device, "vendor" | "model"> & { kind?: string }): Variant[] {
  const v = norm(d.vendor);
  const code = v === "redragon" ? d.model.match(/\b[KMHGS]\d{3}[A-Z]?(-[A-Z]{1,3})?\b/i)?.[0] : undefined;
  const find = (n: string) => index.get(`${v}|${norm(n)}`)?.find((e) => fits(e, d.kind))?.variants;
  return find(d.model) ?? (code ? find(code) : undefined) ?? [];
}

const BRANDS: Record<string, string> = { logitech: "Logitech", hyperx: "HyperX", redragon: "Redragon", attackshark: "Attack Shark", atk: "ATK", vxe: "VXE", delux: "Delux" };
/** Modelos com foto, para quem precisa dizer qual é o seu. */
export const knownModels = (kind: string): string[] =>
  [...new Set((catalog.photos as Entry[]).filter((e) => typed(e) === (kind === "headphones" ? "headset" : kind)).map((e) => `${BRANDS[e.vendor] ?? e.vendor} ${e.names[0]}`))].sort((a, b) => a.localeCompare(b, "pt", { numeric: true }));

/** Mesmo arquivo em até 2400 px. Os servidores dos fabricantes nunca ampliam além do original. */
export function bigger(url: string): string | null {
  const out = large(url);
  return out === url ? null : out;
}

const ready = new Map<string, Promise<string>>();
/** Endereços já resolvidos: trocar de tela mostra a imagem no mesmo quadro, sem piscar. */
const done = new Map<string, string>();
export const cached = (url: string) => done.get(url);

const tones = new Map<string, string>();
/** Cor que domina a foto, usada na luz ambiente. Aparelho preto ou branco fica com a luz neutra. */
export function learnTone(url: string, img: HTMLImageElement) {
  if (tones.has(url) || !img.naturalWidth) return;
  const c = new OffscreenCanvas(28, 28).getContext("2d", { willReadFrequently: true })!;
  c.drawImage(img, 0, 0, 28, 28);
  const p = c.getImageData(0, 0, 28, 28).data;
  let [r, g, b, w, n] = [0, 0, 0, 0, 0];
  for (let i = 0; i < p.length; i += 4) {
    if (p[i + 3]! < 128) continue;
    const s = Math.max(p[i]!, p[i + 1]!, p[i + 2]!) - Math.min(p[i]!, p[i + 1]!, p[i + 2]!);
    n++;
    w += s; r += p[i]! * s; g += p[i + 1]! * s; b += p[i + 2]! * s;
  }
  tones.set(url, n && w / n > 26 ? `rgb(${Math.round(r / w)} ${Math.round(g / w)} ${Math.round(b / w)})` : "");
}
export function toneOf(d?: Pick<Device, "vendor" | "model" | "kind" | "finish">): string | undefined {
  const v = d ? photosOf(d) : [];
  return tones.get((v.find((x) => x.color === d!.finish) ?? v[0])?.url ?? "") || undefined;
}

const STORE = "photos-v2";

/** Endereço local da foto já recortada. Rejeita se a foto não puder ser obtida. */
export function photo(url: string): Promise<string> {
  let p = ready.get(url);
  if (!p) {
    p = load(url).then(URL.createObjectURL);
    ready.set(url, p);
    p.then((s) => done.set(url, s), () => ready.delete(url));
  }
  return p;
}

let tidy = false;
async function load(url: string): Promise<Blob> {
  if (!tidy) {
    tidy = true;
    // Recortes feitos por versões anteriores.
    void caches.keys().then((all) => all.filter((k) => k.startsWith("photos-") && k !== STORE).forEach((k) => void caches.delete(k)));
  }
  const store = await caches.open(STORE);
  const hit = await store.match(url);
  if (hit) return hit.blob();
  const out = await cut(await fetched(url), hollow.has(large(url)));
  await store.put(url, new Response(out, { headers: { "content-type": out.type } }));
  return out;
}

async function fetched(url: string): Promise<Blob> {
  // Este site não libera a leitura por página web: quem baixa é o motor, que só aceita este endereço.
  if (!import.meta.env.DEV && url.startsWith("https://www.deluxworld.com/")) {
    const { invoke } = await import("@tauri-apps/api/core");
    const raw = atob(await invoke<string>("call", { cmd: "photo.fetch", args: { url } }));
    return new Blob([Uint8Array.from(raw, (c) => c.charCodeAt(0))]);
  }
  // Em desenvolvimento passa pelo servidor local, que só aceita endereços do catálogo.
  const r = await fetch(import.meta.env.DEV ? `/photo?u=${encodeURIComponent(url)}` : url, { credentials: "omit", referrerPolicy: "no-referrer" });
  if (!r.ok) throw new Error(`HTTP ${r.status}`);
  return r.blob();
}

/* Um worker só, criado quando há foto nova e encerrado quando a fila esvazia. */
let worker: Worker | null = null;
let seq = 0;
const waiting = new Map<number, { ok: (b: Blob) => void; no: (e: Error) => void }>();
function cut(blob: Blob, holes: boolean): Promise<Blob> {
  worker ??= new Worker(new URL("./cutout.worker.ts", import.meta.url), { type: "module" });
  worker.onmessage = (e: MessageEvent<{ id: number; blob?: Blob; error?: string }>) => {
    const w = waiting.get(e.data.id);
    waiting.delete(e.data.id);
    if (e.data.blob) w?.ok(e.data.blob);
    else w?.no(new Error(e.data.error));
    if (!waiting.size) {
      worker?.terminate();
      worker = null;
    }
  };
  const id = ++seq;
  return new Promise((ok, no) => {
    waiting.set(id, { ok, no });
    worker!.postMessage({ id, blob, holes });
  });
}
