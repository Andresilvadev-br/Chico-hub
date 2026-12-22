/** Divide os aparelhos em linhas sem deixar buracos. `span` é quantas colunas cada um pede. */
export function rows<T>(items: T[], span: (t: T) => number, width: number): T[][] {
  const total = items.reduce((n, i) => n + span(i), 0);
  if (!total) return [];
  const max = Math.max(1, Math.min(total, Math.floor(width / 235)));
  const ideal = Math.max(1, Math.min(max, Math.round(width / 330)));
  let best: { cost: number; out: T[][] } | undefined;
  for (let cols = Math.max(1, ideal - 1); cols <= Math.min(max, ideal + 1); cols++) {
    const left = [...items];
    const out: T[][] = [];
    let waste = 0;
    while (left.length) {
      const row: T[] = [];
      let free = cols;
      for (let i = 0; i < left.length && free > 0; ) {
        const s = Math.min(cols, span(left[i]!));
        if (s <= free) {
          row.push(...left.splice(i, 1));
          free -= s;
        } else i++;
      }
      waste += free / cols;
      out.push(row);
    }
    const cost = waste * 3 + Math.abs(cols - ideal);
    if (!best || cost < best.cost) best = { cost, out };
  }
  return best!.out;
}

export interface Box { x: number; y: number; w: number; h: number }
/** Composição do início conforme a quantidade: palco único, dupla, destaque com pilha, ou fileiras. */
export function compose(spans: number[], W: number, H: number, gap: number): { boxes: Box[]; height: number } {
  const n = spans.length;
  const boxes: Box[] = Array.from({ length: n });
  const line = (cells: number[][], weights: number[], y: number, h: number) => {
    const sum = weights.reduce((a, b) => a + b, 0);
    const free = W - gap * (cells.length - 1);
    let x = 0;
    cells.forEach((c, i) => {
      const w = (free * weights[i]!) / sum;
      const each = (h - gap * (c.length - 1)) / c.length;
      c.forEach((id, j) => (boxes[id] = { x, y: y + j * (each + gap), w, h: each }));
      x += w + gap;
    });
  };
  const tall = Math.min(H, 1100);
  if (!n) return { boxes, height: 0 };
  if (W < 560) {
    const h = Math.max(250, Math.min(340, (H - gap * (n - 1)) / n));
    spans.forEach((_, i) => (boxes[i] = { x: 0, y: i * (h + gap), w: W, h }));
    return { boxes, height: n * (h + gap) - gap };
  }
  const pile = (tall - gap) / 2 >= 215;
  if (n === 1) line([[0]], [1], 0, tall);
  else if (n === 2) line([[0], [1]], [1.18 * Math.sqrt(spans[0]!), Math.sqrt(spans[1]!)], 0, tall);
  else if (n === 3 && W >= 820 && pile) line([[0], [1, 2]], [1.42, 1], 0, tall);
  else if (n === 4 && W >= 1380 && pile) line([[0], [1, 2], [3]], [1.3, 1.1, 1], 0, tall);
  else if (n === 5 && W >= 1380 && pile) line([[0], [1, 2], [3, 4]], [1.35, 1, 1], 0, tall);
  else {
    const list = rows(spans.map((s, i) => ({ s, i })), (x) => x.s, W);
    const h = Math.max(252, Math.min(620, (H - gap * (list.length - 1)) / list.length));
    list.forEach((r, k) => {
      // Alterna o destaque entre as fileiras para não virar uma grade uniforme.
      const lead = k % 2 ? r.length - 1 : 0;
      line(r.map((x) => [x.i]), r.map((x, i) => Math.sqrt(x.s) * (i === lead && r.length > 1 ? 1.2 : 1)), k * (h + gap), h);
    });
    return { boxes, height: list.length * (h + gap) - gap };
  }
  return { boxes, height: tall };
}
