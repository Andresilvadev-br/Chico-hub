<script lang="ts" generics="V extends string">
  import Icon, { type IconName } from "./Icon.svelte";
  let { value, options, onselect, label, icon, small = false }: {
    value: V; options: { value: V; label: string }[]; onselect: (v: V) => void; label: string; icon?: IconName; small?: boolean;
  } = $props();
  let open = $state(false);
  let root: HTMLElement;
  const cur = $derived(options.find((o) => o.value === value));
  function key(e: KeyboardEvent) {
    const items = [...root.querySelectorAll<HTMLElement>("[role=option]")];
    const i = items.indexOf(document.activeElement as HTMLElement);
    if (e.key === "Escape" && open) {
      open = false;
      root.querySelector("button")!.focus();
    } else if ((e.key === "ArrowDown" || e.key === "ArrowUp") && open) {
      e.preventDefault();
      items[(i + (e.key === "ArrowDown" ? 1 : -1) + items.length) % items.length]?.focus();
    }
  }
</script>

<svelte:window onpointerdown={(e) => { if (open && !root.contains(e.target as Node)) open = false; }} />

<div class="menu" class:small bind:this={root} onkeydown={key} role="presentation">
  <button class="top" aria-haspopup="listbox" aria-expanded={open} aria-label={`${label}: ${cur?.label ?? ""}`} onclick={() => (open = !open)}>
    {#if icon}<Icon name={icon} size={18} />{/if}
    <span class="cur">{cur?.label}</span>
    <Icon name="chevron" size={18} />
  </button>
  {#if open}
    <ul role="listbox" aria-label={label}>
      {#each options as o (o.value)}
        <li><button role="option" aria-selected={o.value === value} onclick={() => { open = false; onselect(o.value); }}>
          <span>{o.label}</span>{#if o.value === value}<Icon name="check" size={17} />{/if}
        </button></li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .menu { position: relative; min-width: 0; }
  .top { display: flex; align-items: center; gap: 10px; width: 100%; height: 42px; padding: 0 12px 0 14px; border: 1px solid var(--line); border-radius: 10px; background: var(--tile); font-weight: 580; }
  .top:hover { border-color: color-mix(in srgb, var(--text) 35%, var(--line)); }
  .cur { flex: 1; text-align: left; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .small .top { height: 28px; padding: 0 4px 0 0; border: 0; background: none; font-size: 14px; font-weight: 520; gap: 6px; }
  .small .cur { flex: 0 1 auto; }
  ul { position: absolute; z-index: 20; top: calc(100% + 6px); left: 0; min-width: max(100%, 200px); padding: 6px; border-radius: 12px; border: 1px solid var(--line); background: var(--raised); box-shadow: var(--shadow); animation: pop 0.14s ease-out; }
  li button { display: flex; align-items: center; justify-content: space-between; gap: 14px; width: 100%; min-height: 36px; padding: 0 10px; border-radius: 8px; text-align: left; white-space: nowrap; }
  li button:hover, li button:focus-visible { background: color-mix(in srgb, var(--text) 9%, transparent); }
  li button[aria-selected="true"] { color: var(--accent-text); }
  @keyframes pop { from { opacity: 0; transform: translateY(-4px); } }
  @media (prefers-reduced-motion: reduce) { ul { animation: none; } }
</style>
