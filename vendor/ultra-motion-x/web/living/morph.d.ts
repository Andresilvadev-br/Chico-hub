/**
 * Fluid Morphing Engine: container morphs (size, position, corner radius, colour) and SVG
 * path morphing with continuous velocity and interruption support.
 */
import { type Engine } from "../core/engine.ts";
import type { TransitionOptions } from "../core/spec.ts";
import { type AnimationControls } from "../dom/animate.ts";
export interface MorphOptions extends TransitionOptions {
    engine?: Engine;
}
/**
 * Morphs a container into a new layout state (class/style change) while keeping its corner
 * radius and colours continuous. `apply` performs the state change (e.g. toggles a class).
 */
export declare function morphContainer(el: HTMLElement, apply: () => void, opts?: MorphOptions & {
    radius?: number;
    background?: string;
}): Promise<void>;
/** Splits a path into its command skeleton and numeric arguments. */
export declare function parsePath(d: string): {
    skeleton: string;
    numbers: number[];
};
export declare function pathsCompatible(a: string, b: string): boolean;
/** Interpolates two compatible paths (same command structure). */
export declare function interpolatePath(a: string, b: string, t: number): string;
/** Resamples any path to `n` points (browser geometry API) for incompatible morphs. */
export declare function samplePath(d: string, n?: number): Array<[number, number]>;
/**
 * Morphs an SVG `<path>` to `to`. Compatible paths interpolate their numbers directly;
 * otherwise both shapes are resampled to polygons. Interrupting with a new call continues
 * from the current shape.
 */
export declare function morphPath(path: SVGPathElement, to: string, opts?: MorphOptions & {
    samples?: number;
}): AnimationControls;
