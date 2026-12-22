<script lang="ts">
  let { value = $bindable(), min = 0, max = 100, step = 1, label, color = "var(--accent)", unit = "%", field = true, oninput }: {
    value: number; min?: number; max?: number; step?: number; label: string; color?: string; unit?: string; field?: boolean; oninput?: () => void;
  } = $props();
  const p = $derived((value - min) / (max - min));
  let held = $state(false);
  function typed(e: Event) {
    const el = e.currentTarget as HTMLInputElement;
    const n = Number(el.value.replace(",", "."));
    if (Number.isFinite(n) && el.value.trim()) {
      value = Math.min(max, Math.max(min, Math.round((n - min) / step) * step + min));
      oninput?.();
    }
    el.value = String(value);
  }
</script>

<!-- `--p` é uma propriedade registrada: mudar de perfil faz a barra correr até o valor; arrastar é imediato. -->
<div class="slider" class:held style:--p={p} style:--c={color}>
  <span class="rail">
    <span class="fill"></span><span class="thumb"></span>
    <input type="range" {min} {max} {step} bind:value {oninput} aria-label={label} onpointerdown={() => (held = true)} onpointerup={() => (held = false)} onpointercancel={() => (held = false)} />
  </span>
  {#if field}
    <span class="field num"><input type="text" inputmode="numeric" value={String(value)} onchange={typed} aria-label={label} />{#if unit}<span>{unit}</span>{/if}</span>
  {/if}
</div>

<style>
  @property --p { syntax: "<number>"; inherits: true; initial-value: 0; }
  .slider { display: flex; align-items: center; gap: 14px; width: 100%; min-width: 0; transition: --p 0.28s var(--ease); }
  .slider.held { transition: none; }
  .rail { position: relative; flex: 1; min-width: 0; height: 24px; }
  .rail::before, .fill { content: ""; position: absolute; top: 10px; left: 0; height: 4px; border-radius: 4px; }
  .rail::before { right: 0; background: var(--track); box-shadow: inset 0 1px 1px rgb(0 0 0 / 0.35); }
  .fill { width: calc(8px + var(--p) * (100% - 16px)); background: linear-gradient(90deg, color-mix(in srgb, var(--c) 62%, transparent), var(--c)); }
  .thumb { position: absolute; top: 4px; left: calc(var(--p) * (100% - 16px)); width: 16px; height: 16px; border-radius: 50%; background: linear-gradient(180deg, #fff, #cfd5df); box-shadow: 0 1px 4px rgb(0 0 0 / 0.5); transition: box-shadow 0.14s, scale 0.12s var(--ease); }
  .rail:hover .thumb, input:focus-visible ~ .thumb { box-shadow: 0 1px 4px rgb(0 0 0 / 0.5), 0 0 0 5px color-mix(in srgb, var(--c) 28%, transparent); }
  .held .thumb { scale: 1.18; }
  input[type="range"] { appearance: none; position: absolute; inset: 0; width: 100%; height: 100%; margin: 0; opacity: 0; cursor: pointer; }
  input[type="range"]::-webkit-slider-thumb { width: 16px; height: 24px; }
  .rail:has(:focus-visible) .thumb { outline: 2px solid var(--accent-text); outline-offset: 3px; }
  .field { display: flex; align-items: center; justify-content: flex-end; gap: 2px; width: 64px; height: 32px; padding: 0 9px; border: 1px solid var(--line); border-radius: 8px; background: none; color: var(--dim); font-size: 14px; }
  .field:focus-within { border-color: var(--accent-text); }
  .field input { width: 100%; min-width: 0; border: 0; outline: 0; background: none; text-align: right; color: var(--text); padding: 0; user-select: text; }
</style>
