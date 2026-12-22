/**
 * Liquid Layout: FLIP-based layout transitions. Measure → mutate → measure → animate the
 * inverted transform back to identity with physics. Elements already moving keep their
 * velocity, so rapid successive layout changes stay continuous.
 */
import { type Engine } from "../core/engine.ts";
import { type TransitionOptions } from "../core/spec.ts";
export interface LayoutOptions extends TransitionOptions {
    engine?: Engine;
    /** "position" only translates; "size" also scales from the old to the new box. */
    mode?: "position" | "size";
    /** Keep border-radius visually constant while scaling. */
    preserveRadius?: boolean;
    /** Stagger between elements (ms). */
    stagger?: number;
    /** Animate elements that appeared during the mutation. */
    enter?: Record<string, number> | false;
}
/**
 * Animates `elements` (or the children of a container) across a DOM/layout mutation.
 * Resolves when every layout animation settles.
 */
export declare function layoutTransition(target: Element | Iterable<Element>, mutate: () => void | Promise<void>, opts?: LayoutOptions): Promise<void>;
/** Plays an exit animation, then removes the element (presence handling). */
export declare function exitAndRemove(el: Element, props?: Record<string, number>, opts?: TransitionOptions & {
    engine?: Engine;
}): Promise<void>;
/**
 * Tracks the layout of a container's children across renders (for frameworks that mutate
 * the DOM themselves, e.g. React/Vue). Call `measure()` after every commit: elements whose
 * layout position changed since the previous call animate from their old position (FLIP),
 * keeping any velocity they already had; new elements fade in.
 */
export declare class LayoutTracker {
    readonly container: Element;
    readonly engine: Engine;
    private last;
    enter: Record<string, number> | false;
    constructor(container: Element, opts?: {
        engine?: Engine;
        enter?: Record<string, number> | false;
    });
    private positions;
    snapshot(): void;
    /** Animates changes since the previous measurement; returns the number of moved elements. */
    measure(): number;
}
