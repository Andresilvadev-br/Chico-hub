/** Teclado ABNT2 por código de varredura: [legenda, código, largura]. `null` é um vão. */
type K = [string, number, number?] | null;
export const KEYS: { main: K[][]; nav: K[][]; pad: K[][] } = {
  main: [
    [["Esc", 0x01], null, ["F1", 0x3b], ["F2", 0x3c], ["F3", 0x3d], ["F4", 0x3e], ["F5", 0x3f], ["F6", 0x40], ["F7", 0x41], ["F8", 0x42], ["F9", 0x43], ["F10", 0x44], ["F11", 0x57], ["F12", 0x58]],
    [["'", 0x29], ["1", 0x02], ["2", 0x03], ["3", 0x04], ["4", 0x05], ["5", 0x06], ["6", 0x07], ["7", 0x08], ["8", 0x09], ["9", 0x0a], ["0", 0x0b], ["-", 0x0c], ["=", 0x0d], ["⌫", 0x0e, 2]],
    [["Tab", 0x0f, 1.5], ["Q", 0x10], ["W", 0x11], ["E", 0x12], ["R", 0x13], ["T", 0x14], ["Y", 0x15], ["U", 0x16], ["I", 0x17], ["O", 0x18], ["P", 0x19], ["´", 0x1a], ["[", 0x1b], ["Enter", 0x1c, 1.5]],
    [["Caps", 0x3a, 1.75], ["A", 0x1e], ["S", 0x1f], ["D", 0x20], ["F", 0x21], ["G", 0x22], ["H", 0x23], ["J", 0x24], ["K", 0x25], ["L", 0x26], ["Ç", 0x27], ["~", 0x28], ["]", 0x2b, 2.25]],
    [["Shift", 0x2a, 1.25], ["\\", 0x56], ["Z", 0x2c], ["X", 0x2d], ["C", 0x2e], ["V", 0x2f], ["B", 0x30], ["N", 0x31], ["M", 0x32], [",", 0x33], [".", 0x34], [";", 0x35], ["/", 0x73], ["Shift", 0x36, 1.75]],
    [["Ctrl", 0x1d, 1.25], ["Win", 0xe05b, 1.25], ["Alt", 0x38, 1.25], ["", 0x39, 6.25], ["AltGr", 0xe038, 1.25], ["Win", 0xe05c, 1.25], ["Menu", 0xe05d, 1.25], ["Ctrl", 0xe01d, 1.25]],
  ],
  nav: [
    [["PrtSc", 0xe037], ["ScrLk", 0x46], ["Pause", 0x45e1]],
    [["Ins", 0xe052], ["Home", 0xe047], ["PgUp", 0xe049]],
    [["Del", 0xe053], ["End", 0xe04f], ["PgDn", 0xe051]],
    [],
    [null, ["↑", 0xe048], null],
    [["←", 0xe04b], ["↓", 0xe050], ["→", 0xe04d]],
  ],
  pad: [
    [],
    [["Num", 0x45], ["/", 0xe035], ["*", 0x37], ["-", 0x4a]],
    [["7", 0x47], ["8", 0x48], ["9", 0x49], ["+", 0x4e]],
    [["4", 0x4b], ["5", 0x4c], ["6", 0x4d], [".", 0x7e]],
    [["1", 0x4f], ["2", 0x50], ["3", 0x51], ["Enter", 0xe01c]],
    [["0", 0x52, 2], [",", 0x53], null],
  ],
};

export interface Cap { label: string; scan: number; x: number; y: number; w: number }
/** Posição de cada tecla, em unidades de tecla, para o formato do aparelho. */
export function caps(layout: string): { list: Cap[]; w: number; h: number } {
  const list: Cap[] = [];
  const small = layout === "60";
  const part = (rows: K[][], x0: number, width: number) => rows.forEach((row, r) => {
    if (small && !r) return;
    const sum = row.reduce((a, k) => a + (k?.[2] ?? 1), 0);
    // A fileira de função tem vãos: o que sobra vai para depois do Esc e entre os grupos de quatro.
    const spare = r === 0 && row.length > 4 ? (width - sum + 1) / 3 : 0;
    let x = x0;
    row.forEach((k, i) => {
      if (!k) { if (r !== 0 || row.length <= 4) x += 1; else x += spare; return; }
      const first = small && r === 1 && i === 0;
      const w = Math.round((k[2] ?? 1) * 100) / 100;
      list.push({ label: first ? "Esc" : k[0], scan: first ? 0x01 : k[1], x, y: small ? r - 1 : r === 0 ? 0 : r + 0.25, w });
      x += w;
      if (r === 0 && (i === 5 || i === 9)) x += spare;
    });
  });
  part(KEYS.main, 0, 15);
  if (layout !== "60") part(KEYS.nav, 15.35, 3);
  if (layout === "full") part(KEYS.pad, 18.7, 4);
  return { list, w: Math.max(...list.map((k) => k.x + k.w)), h: Math.max(...list.map((k) => k.y)) + 1 };
}
