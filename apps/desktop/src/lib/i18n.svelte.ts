import { en } from "./en.ts";

export type Locale = "pt-BR" | "en";
let locale = $state<Locale>("pt-BR");

/** O próprio texto em português é a chave; `{x}` recebe os parâmetros. */
export function t(s: string, p?: Record<string, string | number>): string {
  let out = locale === "en" ? (en[s] ?? s) : s;
  if (p) for (const k in p) out = out.replace(`{${k}}`, String(p[k]));
  return out;
}
export function setLocale(l: Locale) {
  locale = l;
  document.documentElement.lang = l;
}
