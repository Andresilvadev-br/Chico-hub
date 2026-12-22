/**
 * Spatial UI: depth layers, controlled perspective, pointer tilt and parallax. Everything is
 * optional, scaled by Motion DNA intensity and the accessibility intensity cap, and disabled
 * under reduced motion.
 */
import { type Engine } from "../core/engine.ts";
export interface TiltOptions {
    engine?: Engine;
    /** Maximum rotation in degrees. */
    max?: number;
    perspective?: number;
    /** Lift towards the viewer (px) while hovered. */
    lift?: number;
}
export declare function tilt(el: HTMLElement, opts?: TiltOptions): () => void;
export interface ParallaxOptions {
    engine?: Engine;
    source?: "pointer" | "scroll";
    /** Maximum translation (px) for depth 1. */
    range?: number;
}
/**
 * Parallax for elements with `data-depth` (0 = static, 1 = full range, negative = opposite).
 * Scroll parallax reads scroll position once per frame (batched read phase).
 */
export declare function parallax(layers: Iterable<HTMLElement>, opts?: ParallaxOptions): () => void;
/** Assigns depth (translateZ + subtle scale) to children of a `preserve-3d` container by `data-layer`. */
export declare function depthStack(container: HTMLElement, opts?: {
    engine?: Engine;
    perspective?: number;
}): void;
