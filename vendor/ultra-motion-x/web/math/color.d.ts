/** sRGB ⇄ OKLab conversion and perceptual colour interpolation (mirrors umx-core). */
export interface Rgba {
    r: number;
    g: number;
    b: number;
    a: number;
}
export declare function rgbaToOklab(c: Rgba): [number, number, number, number];
export declare function oklabToRgba([L, A, B, alpha]: [number, number, number, number]): Rgba;
/** Parses hex, rgb()/rgba() and `transparent`. Returns null for unsupported syntax. */
export declare function parseColor(input: string): Rgba | null;
export declare function formatColor(c: Rgba): string;
/** Interpolates two colours in OKLab (progress may overshoot for springs; output is clamped). */
export declare function mixColor(a: Rgba, b: Rgba, t: number): Rgba;
