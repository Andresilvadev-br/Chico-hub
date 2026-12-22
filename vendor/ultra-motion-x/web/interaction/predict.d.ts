/** Linear extrapolation of a pointer `aheadMs` into the future. */
export declare function predictPosition(x: number, y: number, vx: number, vy: number, aheadMs: number): {
    x: number;
    y: number;
};
/** Where a fling released now would come to rest (exponential decay projection). */
export declare function projectRelease(position: number, velocity: number, timeConstant?: number): number;
export interface IntentTowardOptions {
    /** How far ahead (ms) to project the pointer. */
    horizon?: number;
    /** Minimum speed (px/s) for a prediction to count. */
    minSpeed?: number;
    /** Called once when the pointer is predicted to reach the element (non-destructive work only). */
    onPredict: (el: Element) => void;
}
/**
 * Hover-intent prediction: fires `onPredict` when the pointer trajectory is heading into one
 * of `elements` within `horizon` ms, typically to warm resources before the actual hover.
 */
export declare function predictIntent(elements: Iterable<Element>, opts: IntentTowardOptions): () => void;
export declare function segmentHitsRect(x0: number, y0: number, x1: number, y1: number, r: {
    left: number;
    top: number;
    right: number;
    bottom: number;
}): boolean;
