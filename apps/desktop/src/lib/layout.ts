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
