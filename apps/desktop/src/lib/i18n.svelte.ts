import { en } from "./en.ts";

export type Locale = "pt-BR" | "en";
let locale = $state<Locale>("pt-BR");

/** O próprio texto em português é a chave; `{x}` recebe os parâmetros. */
export function t(s: string, p?: Record<string, string | number>): string {
  let out = locale === "en" ? english(s) : s;
  if (import.meta.env.DEV && locale === "en" && !(s in en)) ((window as { missing?: Set<string> }).missing ??= new Set()).add(s);
  if (p) for (const k in p) out = out.replace(`{${k}}`, String(p[k]));
  return out;
}
/** O motor junta detalhes a algumas mensagens: "motivo: detalhe" e "texto 12". */
function english(s: string): string {
  if (en[s]) return en[s];
  const cut = s.indexOf(": ");
  if (cut > 0) return `${english(s.slice(0, cut))}: ${english(s.slice(cut + 2))}`;
  const [, text, n] = /^(.+?) (-?\d+%?)$/.exec(s) ?? [];
  return text && en[text] ? `${en[text]} ${n}` : s;
}
export function setLocale(l: Locale) {
  locale = l;
  document.documentElement.lang = l;
}
