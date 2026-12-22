<script lang="ts">
  let { on, label, onclick, disabled = false }: { on: boolean; label: string; onclick: () => void; disabled?: boolean } = $props();
</script>

<button class="tog" role="switch" aria-checked={on} aria-label={label} {disabled} {onclick}><i></i></button>

<style>
  .tog { flex: none; width: 48px; height: 28px; padding: 3px; border-radius: 20px; background: var(--track); transition: background 0.18s; }
  i { display: block; width: 22px; height: 22px; border-radius: 50%; background: #fff; transition: transform 0.22s cubic-bezier(0.2, 0.9, 0.3, 1.25); }
  [aria-checked="true"] { background: var(--accent); }
  [aria-checked="true"] i { transform: translateX(20px); }
</style>
