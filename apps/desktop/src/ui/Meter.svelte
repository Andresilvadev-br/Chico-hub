<script lang="ts">
  /** Nível por canal. `level` é lido fora da reatividade: só mexe em transform. */
  let { id, register }: { id: string; register: (id: string, el: HTMLElement) => () => void } = $props();
  const hook = (el: HTMLElement) => ({ destroy: register(id, el) });
</script>

<div class="meter" use:hook aria-hidden="true"><span><i></i></span><span><i></i></span></div>

<style>
  .meter { display: grid; gap: 3px; }
  span { display: block; height: 3px; border-radius: 3px; background: color-mix(in srgb, var(--track) 60%, transparent); overflow: hidden; }
  i { display: block; height: 100%; background: linear-gradient(to right, #3f86ff 0 58%, #8fb4ff 74%, var(--warn) 84%, var(--bad) 96%); clip-path: inset(0 calc(100% - var(--l, 0) * 100%) 0 0); transition: clip-path 0.09s linear; }
</style>
