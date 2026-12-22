/** Quais aparelhos têm modelo 3D próprio. Só vale o modelo exato ou um que use a mesma carcaça (tools/modelos/familias.json). */
import type { Device, Finish } from "./types.ts";

export interface Model { id: string; /** Nenhuma foto oficial mostra a parte de baixo: ela foi aproximada. */ guess?: boolean }
const norm = (s: string) => s.toLowerCase().normalize("NFD").replace(/[^a-z0-9]/g, "");
const LIST: [RegExp, RegExp, Model][] = [
  [/logitech|logi/, /^(g)?prox(superlight|wireless)$/, { id: "superlight1" }],
  [/logitech|logi/, /^(g)?prox(superlight2|2superlight|2)$/, { id: "superlight2" }],
  [/delux/, /m800pro/, { id: "m800pro" }],
  [/delux/, /^m900(pro(8k|plus)?|ultra)?$/, { id: "m900pro", guess: true }],
  [/vxe/, /^(dragonfly)?r1(s|n|se|pro|promax)?$/, { id: "vxe_r1", guess: true }],
  [/hyperx/, /^alloyorigins60$/, { id: "alloy60", guess: true }],
  [/hyperx/, /^alloyoriginscore$/, { id: "alloycore", guess: true }],
  [/akko|monsgeek/, /^fun60(pro|max)$/, { id: "fun60", guess: true }],
  [/redragon/, /k552/, { id: "k552" }],
  [/redragon/, /k617/, { id: "k617", guess: true }],
];
const MICE = new Set(["superlight1", "superlight2", "m800pro", "m900pro", "vxe_r1"]);
const BRAND = /^(logitech|hyperx|redragon|akko|monsgeek|delux|vxe|atk|vgn)/;

export function modelOf(d: Pick<Device, "vendor" | "model" | "kind">): Model | null {
  let m = norm(d.model);
  const v = norm(d.vendor) + (m.match(BRAND)?.[0] ?? "");
  while (BRAND.test(m)) m = m.replace(BRAND, "");
  const hit = LIST.find(([b, n]) => b.test(v) && n.test(m))?.[2] ?? null;
  // "PRO X" também é nome de headset: o tipo precisa bater.
  return hit && d.kind === (MICE.has(hit.id) ? "mouse" : "keyboard") ? hit : null;
}

/** Cor de cada peça por versão, no mesmo nome de material do arquivo. */
export type Skin = Record<string, { cor: string; rug: number; metal: number; luz: boolean; brilho?: number }>;
const files = import.meta.glob<string>("../assets/modelos/*.glb", { eager: true, query: "?url", import: "default" });
const skins = import.meta.glob<Record<string, Skin>>("../assets/modelos/*.json", { import: "default" });
export const fileOf = (id: string) => files[`../assets/modelos/${id}.glb`]!;
export const skinsOf = (id: string) => skins[`../assets/modelos/${id}.json`]!();

const NAME: Partial<Record<Finish, string>> = { black: "preto", graphite: "preto", white: "branco", pink: "rosa", yellow: "amarelo", lilac: "lilas", red: "fogo" };
export const skinFor = (all: Record<string, Skin>, f: Finish) => all[NAME[f] ?? ""] ?? all.preto ?? Object.values(all)[0]!;
export const finishesOf = (all: Record<string, Skin>) => (Object.keys(NAME) as Finish[]).filter((f) => f !== "graphite" && all[NAME[f]!]);

/** Nome da peça para quem usa e o grupo de ajustes ligado a ela. */
export function part(id: string, keyboard: boolean): { label: string; group?: Device["groups"][number]; key?: string } | null {
  const is = (...p: string[]) => p.some((x) => id.startsWith(x));
  if (keyboard) {
    if (is("tecla_")) return { label: "Tecla {k}", key: KEY[id.slice(6)] ?? id.slice(6).toUpperCase(), group: "lighting" };
    if (is("usb")) return { label: "Entrada USB" };
    if (is("pe_", "apoio")) return { label: "Pés" };
    if (is("switch", "haste")) return { label: "Switches" };
    if (is("led", "sinal")) return { label: "Luzes de aviso" };
    return { label: "Carcaça" };
  }
  if (is("tecla_esquerda")) return { label: "Botão esquerdo", group: "buttons" };
  if (is("tecla_direita")) return { label: "Botão direito", group: "buttons" };
  if (is("roda")) return { label: "Roda", group: "buttons" };
  if (is("lateral_frente", "botao_frente")) return { label: "Botão lateral da frente", group: "buttons" };
  if (is("lateral_tras", "botao_tras")) return { label: "Botão lateral de trás", group: "buttons" };
  if (is("botao_dpi")) return { label: "Botão de DPI", group: "sensor" };
  if (is("botao_modo", "chave")) return { label: "Chave de baixo", group: "power" };
  if (is("sensor")) return { label: "Sensor", group: "sensor" };
  if (is("usb")) return { label: "Entrada USB", group: "power" };
  if (is("receptor")) return { label: "Receptor sem fio" };
  if (is("tampa", "pinos")) return { label: "Tampa de baixo" };
  if (is("pe_")) return { label: "Pés deslizantes" };
  if (is("led")) return { label: "Luz de aviso" };
  if (is("base")) return { label: "Base" };
  return { label: "Carcaça" };
}
const KEY: Record<string, string> = {
  esc: "Esc", tab: "Tab", caps: "Caps Lock", enter: "Enter", backspace: "Backspace", espaco: "Espaço", win: "Windows", menu: "Menu", fn: "Fn", shift_e: "Shift esquerdo", shift_d: "Shift direito", ctrl_e: "Ctrl esquerdo", ctrl_d: "Ctrl direito",
  alt_e: "Alt esquerdo", alt_d: "Alt direito", menos: "-", igual: "=", abre: "[", fecha: "]", barra_inv: "\\", ponto_virg: ";", aspas: "'", virgula: ",", ponto: ".", barra: "/", crase: "`", prtsc: "Print Screen", scrlk: "Scroll Lock", pause: "Pause",
  ins: "Insert", home: "Home", pgup: "Page Up", del: "Delete", end: "End", pgdn: "Page Down", cima: "seta para cima", baixo: "seta para baixo", esq: "seta para a esquerda", dir: "seta para a direita",
};
