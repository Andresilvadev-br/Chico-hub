/** Texto da interface; `{x}` recebe os parâmetros. O aplicativo é só em português do Brasil. */
export function t(s: string, p?: Record<string, string | number>): string {
  let out = s;
  if (p) for (const k in p) out = out.replace(`{${k}}`, String(p[k]));
  return out;
}
