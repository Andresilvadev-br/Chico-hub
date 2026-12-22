/**
 * Immediate interaction feedback: press, hover, focus and magnetic attraction.
 * Feedback starts on `pointerdown` (not `click`) so the response is visible on the very
 * next frame. Nothing here calls `preventDefault`: native behaviour is preserved.
 */
import { type Engine } from "../core/engine.ts";
export interface PressOptions {
    engine?: Engine;
    /** Scale while pressed (default from Motion DNA). */
    scale?: number;
    /** Extra offset in px while pressed (e.g. 1 for a subtle push). */
    y?: number;
    onPress?: () => void;
    onRelease?: (cancelled: boolean) => void;
}
export declare function press(el: HTMLElement, opts?: PressOptions): () => void;
export interface HoverOptions {
    engine?: Engine;
    lift?: number;
    scale?: number;
}
/** Hover lift for fine pointers only (touch devices never get stuck hover states). */
export declare function hover(el: HTMLElement, opts?: HoverOptions): () => void;
export interface MagneticOptions {
    engine?: Engine;
    /** Activation radius in px around the element centre. */
    radius?: number;
    /** 0..1 */
    strength?: number;
}
/** Magnetic attraction toward the pointer (decorative; disabled under reduced motion). */
export declare function magnetic(el: HTMLElement, opts?: MagneticOptions): () => void;
