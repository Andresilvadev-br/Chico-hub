<script lang="ts">
  let { value = $bindable(), min = 0, max = 100, step = 1, label, color = "var(--accent)", unit = "%", field = true, oninput }: {
    value: number; min?: number; max?: number; step?: number; label: string; color?: string; unit?: string; field?: boolean; oninput?: () => void;
  } = $props();
  const p = $derived(((value - min) / (max - min)) * 100);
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

<div class="slider" style:--p={`${p}%`} style:--c={color}>
  <input type="range" {min} {max} {step} bind:value {oninput} aria-label={label} />
  {#if field}
    <span class="field num"><input type="text" inputmode="numeric" value={String(value)} onchange={typed} aria-label={label} /><span>{unit}</span></span>
  {/if}
</div>

<style>
  .slider { display: flex; align-items: center; gap: 14px; width: 100%; min-width: 0; }
  input[type="range"] { appearance: none; flex: 1; min-width: 0; height: 24px; margin: 0; background: none; cursor: pointer; }
  input[type="range"]::-webkit-slider-runnable-track { height: 4px; border-radius: 4px; background: linear-gradient(to right, var(--c) var(--p), var(--track) var(--p)); }
  input[type="range"]::-webkit-slider-thumb { appearance: none; width: 16px; height: 16px; margin-top: -6px; border-radius: 50%; background: #fff; box-shadow: 0 1px 4px rgb(0 0 0 / 0.5); transition: box-shadow 0.15s; }
  input[type="range"]:hover::-webkit-slider-thumb { box-shadow: 0 1px 4px rgb(0 0 0 / 0.5), 0 0 0 5px color-mix(in srgb, var(--c) 30%, transparent); }
  .field { display: flex; align-items: center; justify-content: flex-end; gap: 2px; width: 64px; height: 32px; padding: 0 9px; border: 1px solid var(--line); border-radius: 8px; color: var(--dim); font-size: 14px; }
  .field:focus-within { border-color: var(--accent-text); }
  .field input { width: 100%; min-width: 0; border: 0; outline: 0; background: none; text-align: right; color: var(--text); padding: 0; user-select: text; }
</style>
