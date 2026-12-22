/** Recorte de fotos de produto. Roda em um worker. */
export async function cutout(bmp: ImageBitmap, holes: boolean): Promise<Blob> {
  const { width: w, height: h } = bmp;
  const cv = new OffscreenCanvas(w, h);
  const cx = cv.getContext("2d", { willReadFrequently: true })!;
  cx.drawImage(bmp, 0, 0);
  const img = cx.getImageData(0, 0, w, h);
  const box = isolate(img.data, w, h, holes);
  cx.putImageData(img, 0, 0);
  const out = new OffscreenCanvas(box.w, box.h);
  out.getContext("2d")!.drawImage(cv, -box.x, -box.y);
  return out.convertToBlob({ type: "image/webp", quality: 0.92 });
}

/** Remove o fundo branco, mantém só o maior objeto e devolve a caixa que o contém. */
export function isolate(px: Uint8ClampedArray, w: number, h: number, holes = false) {
  const n = w * h;
  const corner = [0, w - 1, n - w, n - 1];
  const opaque = corner.every((i) => px[i * 4 + 3]! > 250);
  if (opaque && corner.every((i) => light(px, i) >= 244)) unwhite(px, w, h, holes);

  // Componentes ligados: descarta receptor, base e acessórios fotografados ao lado.
  const label = new Int32Array(n);
  const stack = new Int32Array(n);
  let best = 0, bestSize = 0, id = 0;
  const boxes: { x0: number; y0: number; x1: number; y1: number }[] = [];
  for (let s = 0; s < n; s++) {
    if (label[s] || px[s * 4 + 3]! < 24) continue;
    label[s] = ++id;
    let top = 0, size = 0;
    const b = { x0: w, y0: h, x1: 0, y1: 0 };
    stack[top++] = s;
    while (top) {
      const i = stack[--top]!;
      const x = i % w, y = (i / w) | 0;
      size++;
      if (x < b.x0) b.x0 = x;
      if (x > b.x1) b.x1 = x;
      if (y < b.y0) b.y0 = y;
      if (y > b.y1) b.y1 = y;
      for (const [ok, j] of [[x > 0, i - 1], [x < w - 1, i + 1], [y > 0, i - w], [y < h - 1, i + w]] as const)
        if (ok && !label[j] && px[j * 4 + 3]! >= 24) { label[j] = id; stack[top++] = j; }
    }
    boxes[id] = b;
    if (size > bestSize) { bestSize = size; best = id; }
  }
  if (!best) return { x: 0, y: 0, w, h };
  for (let i = 0; i < n; i++) if (label[i] !== best) px[i * 4 + 3] = 0;
  const b = boxes[best]!;
  return { x: b.x0, y: b.y0, w: b.x1 - b.x0 + 1, h: b.y1 - b.y0 + 1 };
}

const light = (px: Uint8ClampedArray, i: number) => Math.min(px[i * 4]!, px[i * 4 + 1]!, px[i * 4 + 2]!);

function unwhite(px: Uint8ClampedArray, w: number, h: number, holes: boolean) {
  const n = w * h;
  const L = new Uint8Array(n);
  for (let i = 0; i < n; i++) L[i] = light(px, i);
  const stack = new Int32Array(n);
  const near = (i: number, f: (j: number) => void) => {
    const x = i % w;
    if (x > 0) f(i - 1);
    if (x < w - 1) f(i + 1);
    if (i >= w) f(i - w);
    if (i < n - w) f(i + w);
  };
  const outside = (limit: number) => {
    const bg = new Uint8Array(n);
    let top = 0;
    const seed = (i: number) => { if (!bg[i] && L[i]! >= limit) { bg[i] = 1; stack[top++] = i; } };
    for (let x = 0; x < w; x++) { seed(x); seed(n - w + x); }
    for (let y = 0; y < h; y++) { seed(y * w); seed(y * w + w - 1); }
    while (top) near(stack[--top]!, seed);
    return bg;
  };
  /** Fração do contorno que encosta em algo escuro logo para dentro. */
  const darkness = (bg: Uint8Array) => {
    let edge = 0, dark = 0;
    for (let i = 0; i < n; i++) {
      if (!bg[i]) continue;
      near(i, (j) => {
        if (bg[j]) return;
        edge++;
        for (let k = 1; k <= 7; k++) { const m = j + (j - i) * k; if (m >= 0 && m < n && L[m]! < 165) { dark++; break; } }
      });
    }
    return edge ? dark / edge : 0;
  };
  // Aparelho branco: limite colado no tom do fundo. Escuro: folga para levar junto o ruído do JPEG.
  const strict = Math.min(253, L[0]! - 1);
  let bg = outside(strict);
  const dark = darkness(bg) > 0.6;
  const limit = dark ? Math.min(236, strict) : strict;
  if (dark) bg = outside(limit);

  if (holes) {
    // Lascas de fundo entre a haste e a concha são pequenas, mas totalmente brancas.
    const look = Math.max(7, Math.round((7 * w) / 1200));
    const seen = new Uint8Array(bg);
    for (let s = 0; s < n; s++) {
      if (seen[s] || L[s]! < limit) continue;
      const region = [s];
      seen[s] = 1;
      let edge = 0, hard = 0, pure = 0;
      for (let k = 0; k < region.length; k++) {
        const i = region[k]!;
        if (L[i]! >= 252) pure++;
        near(i, (j) => {
          if (L[j]! >= limit) { if (!seen[j]) { seen[j] = 1; region.push(j); } return; }
          edge++;
          for (let q = 1; q <= look; q++) { const m = j + (j - i) * q; if (m >= 0 && m < n && L[m]! < 165) { hard++; break; } }
        });
      }
      const size = region.length / n;
      if (hard > edge * 0.6 && (size > 0.0006 || (size > 0.00004 && pure > region.length * 0.6))) for (const i of region) bg[i] = 1;
    }
  }

  for (let i = 0; i < n; i++) if (bg[i]) px[i * 4 + 3] = 0;
  if (!dark) {
    // Sem contraste para estimar mistura: regulariza o contorno pela média da vizinhança.
    const R = Math.max(2, Math.round(w / 260));
    const sum = new Uint32Array((w + 1) * (h + 1));
    for (let y = 0; y < h; y++) for (let x = 0, r = 0; x < w; x++) {
      r += bg[y * w + x]!;
      sum[(y + 1) * (w + 1) + x + 1] = sum[y * (w + 1) + x + 1]! + r;
    }
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const x0 = Math.max(0, x - R), x1 = Math.min(w, x + R + 1), y0 = Math.max(0, y - R), y1 = Math.min(h, y + R + 1);
      const out = sum[y1 * (w + 1) + x1]! - sum[y0 * (w + 1) + x1]! - sum[y1 * (w + 1) + x0]! + sum[y0 * (w + 1) + x0]!;
      const f = out / ((x1 - x0) * (y1 - y0));
      px[(y * w + x) * 4 + 3] = Math.max(0, Math.min(1, (0.6 - f) / 0.2)) * 255;
    }
    return;
  }
  // Escuro: o anel de transição vira transparência e perde o branco misturado.
  let ring = bg;
  for (let pass = 0; pass < 2; pass++) {
    const next = new Uint8Array(ring);
    for (let i = 0; i < n; i++) {
      if (ring[i]) continue;
      let touch = false;
      near(i, (j) => { if (ring[j]) touch = true; });
      if (!touch) continue;
      next[i] = 1;
      const a = Math.min(1, (255 - L[i]!) / (pass ? 90 : 150));
      const k = Math.max(a, 0.12);
      for (let c = 0; c < 3; c++) px[i * 4 + c] = (px[i * 4 + c]! - 255 * (1 - k)) / k;
      px[i * 4 + 3] = a * 255;
    }
    ring = next;
  }
}
