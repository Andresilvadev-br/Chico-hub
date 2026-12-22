/**
 * Public animation API for DOM elements, MotionValues and plain objects.
 *
 *   animate(el, { x: 100, opacity: 1 })                       // DNA "standard" spring
 *   animate(".card", { scale: [1, 1.05, 1] }, { duration: 400 })
 *   animate(el, { backgroundColor: "#3b82f6" }, { type: "tween", ease: "easeOut" })
 *   const c = animate(el, { y: 0 }, { spring: "bouncy" }); c.reverse(); await c;
 */
import { type Engine } from "../core/engine.ts";
import { type AnimationOutcome, type InterruptPolicy, MotionValue, type Priority, type ValueAnimation } from "../core/motion-value.ts";
import { type TransitionOptions } from "../core/spec.ts";
export type AnimationTarget = Element | string | ArrayLike<Element> | MotionValue | Record<string, unknown>;
export type ValueInput = number | string | null | Array<number | string | null>;
export type StaggerFn = (index: number, total: number) => number;
export interface AnimateOptions extends TransitionOptions {
    engine?: Engine;
    priority?: Priority;
    policy?: InterruptPolicy;
    /** ms between successive targets, or a function returning the delay (ms). */
    stagger?: number | StaggerFn;
    /** Extra repetitions (Infinity for endless loops of time-based animations). */
    repeat?: number;
    repeatType?: "loop" | "reverse";
    /** Per-property transition overrides. */
    transitions?: Record<string, TransitionOptions>;
    /** Run on the compositor via WAAPI when eligible (`true` also allows transforms). */
    compositor?: boolean;
    onUpdate?: (latest: Record<string, number>) => void;
    onComplete?: () => void;
}
export interface AnimationControls extends PromiseLike<AnimationOutcome[]> {
    readonly finished: Promise<AnimationOutcome[]>;
    readonly animations: readonly ValueAnimation[];
    readonly state: "running" | "paused" | "finished";
    play(): void;
    pause(): void;
    /** Stops where it is and settles as cancelled. */
    cancel(): void;
    stop(): void;
    /** Jumps to the end. */
    complete(): void;
    reverse(): void;
    /** Seek to `ms` of animation time. */
    seek(ms: number): void;
    speed: number;
}
export declare function resolveElements(target: Element | string | ArrayLike<Element>): Element[];
export declare function staggerDelay(stagger: AnimateOptions["stagger"], i: number, n: number): number;
/** Stagger helper: `stagger(40, { from: "center" })`. */
export declare function stagger(each: number, opts?: {
    from?: "first" | "last" | "center" | number;
    ease?: (p: number) => number;
}): StaggerFn;
/** Animates one or many targets. Returns awaitable playback controls. */
export declare function animate(target: AnimationTarget, values: Record<string, ValueInput> | number, opts?: AnimateOptions): AnimationControls;
/** Sets values immediately (no animation), cancelling running animations on them. */
export declare function set(target: Element | string | ArrayLike<Element>, values: Record<string, number | string>, engine?: Engine): void;
/** Stops every animation on the given elements. */
export declare function stop(target: Element | string | ArrayLike<Element>): void;
/** Returns the live MotionValue driving `prop` of an element (creating it if needed). */
export declare function motionValueOf(el: Element, prop: string, engine?: Engine): MotionValue;
