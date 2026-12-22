<script lang="ts" module>
  const P = {
    menu: "M4 7h16M4 12h10M4 17h13",
    home: "M4 11.5 12 5l8 6.5M6.5 10v9h11v-9",
    mixer: "M6 4v7M6 15v5M12 4v3M12 11v9M18 4v10M18 18v2M3.8 13h4.4M9.8 9h4.4M15.8 16h4.4",
    tiles: "M4 4.5h7v7H4zM14 4.5h6v7h-6zM4 14.5h5v5H4zM12 14.5h8v5h-8z",
    list: "M4 6h16v4H4zM4 14h16v4H4z",
    chevron: "m7 10 5 5 5-5",
    back: "M19 12H5m6-6-6 6 6 6",
    usb: "M9 3.5h6V9H9zM7 9h10v5.5a5 5 0 0 1-10 0zM12 19.5V22",
    wireless: "M12 18.5h.01M8.8 15.3a4.6 4.6 0 0 1 6.4 0M5.9 12.3a8.7 8.7 0 0 1 12.2 0M3 9.2a12.9 12.9 0 0 1 18 0",
    bluetooth: "m7 7.5 10 9L12 21V3l5 4.5-10 9",
    display: "M3.5 5h17v11h-17zM9 20h6M12 16v4",
    internal: "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
    unknown: "M9.5 9.2a2.6 2.6 0 1 1 3.8 2.3c-.9.5-1.3 1-1.3 2M12 17h.01M12 3.5a8.5 8.5 0 1 1 0 17 8.5 8.5 0 0 1 0-17",
    bolt: "M13 3 6 13.5h5L10.5 21 18 10h-5.2z",
    sensor: "M12 3v4M12 17v4M3 12h4M17 12h4M12 7.5a4.5 4.5 0 1 1 0 9 4.5 4.5 0 0 1 0-9",
    buttons: "M12 3a6 6 0 0 1 6 6v6a6 6 0 0 1-12 0V9a6 6 0 0 1 6-6M12 3v8M6 11h12",
    power: "M12 3.5V12M7 6.6a7.5 7.5 0 1 0 10 0",
    memory: "M7 7h10v10H7zM10 10h4v4h-4zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
    lighting: "M12 8.5a3.5 3.5 0 1 1 0 7 3.5 3.5 0 0 1 0-7M12 2.5v2.5M12 19v2.5M2.5 12H5M19 12h2.5M5.3 5.3 7 7M17 17l1.700 1.700M18.700 5.300 17 7M7 17l-1.700 1.700",
    screen: "M12 4.500a7.500 7.500 0 1 0 0 15zM12 4.500a7.500 7.500 0 0 1 0 15",
    microphone: "M12 3.500a3 3 0 0 1 3 3V12a3 3 0 0 1-6 0V6.500a3 3 0 0 1 3-3M5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3",
    micoff: "M9 9V6.500a3 3 0 0 1 5.900-.700M15 10.500V12M9.300 13.300A3 3 0 0 0 13.500 14.600M5.500 11.500a6.500 6.500 0 0 0 10.300 5.300M18.500 11.500a6.500 6.500 0 0 1-.700 2.900M12 18v3M4 4l16 16",
    speaker: "M4 9.500h3.500L12 5.500v13l-4.500-4H4zM15.500 9a4.200 4.200 0 0 1 0 6M18 6.500a7.800 7.800 0 0 1 0 11",
    muted: "M4 9.500h3.500L12 5.500v13l-4.500-4H4zM16 9.500l5 5M21 9.500l-5 5",
    edit: "M5 19l.900-4L16 4.900a1.500 1.500 0 0 1 2.100 0l1 1a1.500 1.500 0 0 1 0 2.100L9 18.100z",
    plus: "M12 5v14M5 12h14",
    close: "m6 6 12 12M18 6 6 18",
    check: "m5 12.500 4.500 4.500L19 7.500",
    minimize: "M6 12h12",
    maximize: "M6.500 6.500h11v11h-11z",
  } as const;
  export type IconName = keyof typeof P;
</script>

<script lang="ts">
  let { name, size = 20 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d={P[name]} /></svg>

<style>
  svg { display: block; flex: none; }
</style>
