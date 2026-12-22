<script lang="ts" module>
  /** Monograma CH em uma malha de 64: o C cortado por duas lâminas e o H como núcleo. */
  export const MARK = {
    spine: "M21 3H45L33 15H26L15 26V38L19 42L10.500 50.500L3 43V21Z",
    shard: "M49.500 3H52L61 12L51.500 21.500L45 15H37.500Z",
    base: "M22 45L26 49H45L51.500 42.500L61 52L52 61H21L13.500 53.500Z",
    core: "M22 25L25.500 21H31V28.500H40V21H49V39L45.500 43H40V35.500H31V43H22Z",
    /** Linha central do C, por onde a luz da abertura corre. */
    trace: "M56 17L48.500 9H23.500L9 23.500V40.500L23.500 55H48.500L56 47",
  };
</script>

<script lang="ts">
  let { size = 26 }: { size?: number } = $props();
  const id = $props.id();
</script>

<!-- As partes têm nome para a abertura animar cada uma. -->
<svg class="logo" width={size} height={size} viewBox="0 0 64 64" aria-hidden="true">
  <defs>
    <linearGradient id={`${id}-m`} gradientUnits="userSpaceOnUse" x1="6" y1="4" x2="52" y2="62"><stop offset="0" stop-color="currentColor" /><stop offset="1" stop-color="currentColor" stop-opacity=".72" /></linearGradient>
    <linearGradient id={`${id}-b`} gradientUnits="userSpaceOnUse" x1="22" y1="4" x2="54" y2="46"><stop offset="0" stop-color="color-mix(in srgb, var(--accent) 55%, #7cf1ff)" /><stop offset="1" stop-color="var(--accent)" /></linearGradient>
  </defs>
  <path class="spine" d={MARK.spine} fill={`url(#${id}-m)`} />
  <path class="base" d={MARK.base} fill={`url(#${id}-m)`} opacity=".62" />
  <path class="shard" d={MARK.shard} fill={`url(#${id}-b)`} />
  <path class="core" d={MARK.core} fill={`url(#${id}-b)`} />
</svg>

<style>
  svg { display: block; flex: none; overflow: visible; }
</style>
