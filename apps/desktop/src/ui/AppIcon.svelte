<script module lang="ts">
  import { app } from "../lib/state.svelte.ts";
  /** O ícone não muda enquanto o programa roda: uma leitura por executável. */
  const seen = new Map<string, Promise<string | null>>();
  function load(id: string) {
    let p = seen.get(id);
    if (!p) seen.set(id, (p = app.api.call<string | null>("audio.icon", { id }).catch(() => null)));
    return p;
  }
</script>

<script lang="ts">
  /** Ícone do próprio executável; sem ele, a inicial do nome. */
  let { id, name, color }: { id: string; name: string; color: string } = $props();
  let src = $state<string | null>();
  $effect(() => {
    let live = true;
    void load(id).then((s) => { if (live) src = s; });
    return () => (live = false);
  });
</script>

{#if src}<img class="badge" {src} alt="" width="42" height="42" />
{:else}<span class="badge" class:letter={src === null} style:--c={color}>{#if src === null}{name[0]}{/if}</span>{/if}
