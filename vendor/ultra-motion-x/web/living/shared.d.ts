/**
 * Shared element transitions: one element keeps its identity across states or screens.
 * Uses the native View Transitions API when available (the platform mechanism is
 * preferred), otherwise a FLIP-based implementation driven by `data-umx-id` attributes.
 */
import { type Engine } from "../core/engine.ts";
import { type TransitionOptions } from "../core/spec.ts";
export interface SharedOptions extends TransitionOptions {
    engine?: Engine;
    /** Cross-fade the outgoing element (when both remain in the DOM). */
    crossfade?: boolean;
}
interface Snapshot {
    rect: DOMRect;
    radius: string;
}
/** Animates `to` so that it appears to grow out of `from`'s position and size. */
export declare function sharedTransition(from: Element, to: Element, opts?: SharedOptions): Promise<void>;
/** Captures rects of every `[data-umx-id]` element under `root` (call before changing the DOM). */
export declare function captureShared(root?: ParentNode): Map<string, Snapshot>;
/** After the DOM changed, animates every element whose `data-umx-id` existed before. */
export declare function animateShared(snapshot: Map<string, Snapshot>, root?: ParentNode, opts?: SharedOptions): Promise<void>;
/**
 * Runs `update` as a view transition: native `document.startViewTransition` when supported
 * and motion is allowed, otherwise the FLIP fallback using `data-umx-id` identities.
 */
export declare function viewTransition(update: () => void | Promise<void>, opts?: SharedOptions & {
    root?: ParentNode;
    native?: boolean;
}): Promise<void>;
export {};
