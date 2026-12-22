<script lang="ts">
  let { size = 26 }: { size?: number } = $props();
</script>

<!-- As partes têm nome para a abertura animar cada uma. -->
<svg class="logo" width={size} height={size} viewBox="180 180 680 664" aria-hidden="true">
  <defs><linearGradient id="logo-a" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#7fa6ff" /><stop offset="1" stop-color="var(--accent)" /></linearGradient></defs>
  <path class="arc" d="M716 330A272 272 0 1 0 716 694" fill="none" stroke="currentColor" stroke-width="124" stroke-linecap="round" />
  <path class="bridge" d="M512 512H792" stroke="var(--accent)" stroke-width="84" stroke-linecap="round" />
  <circle class="core" cx="512" cy="512" r="92" fill="url(#logo-a)" /><circle class="node" cx="792" cy="512" r="62" fill="url(#logo-a)" />
</svg>

<style>
  svg { display: block; flex: none; overflow: visible; }
</style>
