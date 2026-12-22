<script lang="ts">
  import type { Snippet } from "svelte";
  let { title, onclose, children, actions }: { title: string; onclose: () => void; children: Snippet; actions: Snippet } = $props();
  const modal = (el: HTMLDialogElement) => { el.showModal(); };
</script>

<dialog use:modal {onclose} aria-label={title}>
  <h2>{title}</h2>
  <div class="body">{@render children()}</div>
  <div class="acts">{@render actions()}</div>
</dialog>

<style>
  dialog { width: min(480px, calc(100vw - 48px)); max-height: calc(100vh - 48px); padding: 26px; border: 1px solid var(--line); border-radius: var(--r); background: var(--raised); color: var(--text); box-shadow: var(--shadow); }
  dialog[open] { display: grid; grid-template-rows: auto minmax(0, 1fr) auto; gap: 14px; animation: pop 0.16s ease-out; }
  dialog::backdrop { background: rgb(0 0 0 / 0.55); }
  h2 { font-size: 21px; }
  .body { overflow: auto; display: grid; gap: 10px; align-content: start; }
  .acts { display: flex; justify-content: flex-end; gap: 8px; margin-top: 8px; }
  @keyframes pop { from { opacity: 0; transform: translateY(8px); } }
</style>
