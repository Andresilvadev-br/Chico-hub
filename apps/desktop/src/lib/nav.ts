import { animateShared, captureShared } from "@ultra-motion-x/web";
import { tick } from "svelte";
import { app, type Page } from "./state.svelte.ts";

/** Troca de página mantendo a continuidade dos aparelhos (`data-umx-id`). */
export async function go(p: Page) {
  const before = captureShared(document);
  app.page = p;
  await tick();
  void animateShared(before, document, { spring: "standard" });
}
