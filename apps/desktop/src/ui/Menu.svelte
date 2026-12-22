<script lang="ts" generics="V extends string">
  import { D, gsap, motion } from "../lib/motion.svelte.ts";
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
  /** Nasce do botão; abre para cima quando não cabe embaixo. */
  function drop(el: HTMLElement) {
    const r = root.getBoundingClientRect(), up = innerHeight - r.bottom < Math.min(el.scrollHeight, 340) + 14 && r.top > innerHeight - r.bottom;
    if (up) el.classList.add("up");
    if (r.left + el.offsetWidth > innerWidth - 8) el.classList.add("end");
    el.style.maxHeight = `${Math.min(340, (up ? r.top : innerHeight - r.bottom) - 16)}px`;
    el.querySelector("[aria-selected=true]")?.scrollIntoView({ block: "nearest" });
    gsap.fromTo(el, { opacity: 0, scaleY: 0.92, y: motion.px(up ? 6 : -6), transformOrigin: up ? "50% 100%" : "50% 0%" }, { opacity: 1, scaleY: 1, y: 0, duration: motion.d(D.micro), clearProps: "transform" });
  }
  function shut(el: HTMLElement) {
    const d = motion.d(D.press);
    gsap.to(el, { opacity: 0, duration: d });
    return { duration: d * 1000 };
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
    <ul role="listbox" aria-label={label} use:drop out:shut>
      {#each options as o (o.value)}
        <li><button role="option" aria-selected={o.value === value} onclick={() => { open = false; onselect(o.value); }}>
          <span class="o">{o.label}</span>{#if o.value === value}<Icon name="check" size={17} />{/if}
        </button></li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .menu { position: relative; min-width: 0; }
  .top { display: flex; align-items: center; gap: 10px; width: 100%; height: 42px; padding: 0 12px 0 14px; border-radius: 11px; background: var(--surface); box-shadow: var(--metal); font-weight: 580; }
  .top > :global(svg:last-child) { transition: transform 0.2s var(--ease); }
  .top[aria-expanded="true"] > :global(svg:last-child) { transform: rotate(180deg); }
  .top:hover { background: var(--raised); }
  .cur { flex: 1; text-align: left; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .small .top { height: 28px; padding: 0 4px 0 0; background: none; box-shadow: none; font-size: 14px; font-weight: 520; gap: 6px; }
  .small .cur { flex: 0 1 auto; }
  ul { position: absolute; z-index: 20; top: calc(100% + 6px); left: 0; min-width: max(100%, 200px); max-width: calc(100vw - 24px); padding: 6px; border-radius: 13px; background: var(--raised); box-shadow: var(--metal), var(--shadow); overflow: auto; }
  ul:global(.up) { top: auto; bottom: calc(100% + 6px); }
  ul:global(.end) { left: auto; right: 0; }
  li button { display: flex; align-items: center; justify-content: space-between; gap: 14px; width: 100%; min-height: 36px; padding: 0 10px; border-radius: 8px; text-align: left; white-space: nowrap; }
  .o { overflow: hidden; text-overflow: ellipsis; }
  li button:hover, li button:focus-visible { background: color-mix(in srgb, var(--text) 9%, transparent); }
  li button[aria-selected="true"] { color: var(--accent-text); }
</style>
