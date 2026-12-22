<script lang="ts">
  let { on, label, onclick, disabled = false }: { on: boolean; label: string; onclick: () => void; disabled?: boolean } = $props();
</script>

<button class="tog" role="switch" aria-checked={on} aria-label={label} {disabled} {onclick}><i></i></button>

<style>
  .tog { flex: none; width: 48px; height: 28px; padding: 3px; border-radius: 20px; background: var(--track); box-shadow: inset 0 1px 3px rgb(0 0 0 / 0.35); transition: background 0.18s; }
  .tog:disabled { opacity: 0.5; }
  i { display: block; width: 22px; height: 22px; border-radius: 12px; background: linear-gradient(180deg, #fff, #d4d9e2); box-shadow: 0 1px 3px rgb(0 0 0 / 0.4); transition: transform 0.24s cubic-bezier(0.2, 0.9, 0.3, 1.2), width 0.12s; }
  .tog:hover i { box-shadow: 0 1px 3px rgb(0 0 0 / 0.4), 0 0 0 4px rgb(255 255 255 / 0.09); }
  .tog:active i { width: 26px; }
  [aria-checked="true"] { background: var(--accent); }
  [aria-checked="true"] i { transform: translateX(20px); }
  [aria-checked="true"]:active i { transform: translateX(16px); }
</style>
