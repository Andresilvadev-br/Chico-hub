import { type Engine, type Tickable } from "./engine.ts";
import { type AnimationSpec, Generator } from "./generator.ts";
import { type TaskPriority } from "./scheduler.ts";
export type Priority = "decorative" | "ambient" | "normal" | "interaction" | "gesture";
export type InterruptPolicy = "replace" | "queue" | "reject" | "additive";
export type AnimationOutcome = "completed" | "interrupted" | "cancelled" | "rejected";
export type AnimationState = "pending" | "running" | "paused" | "completed" | "interrupted" | "cancelled" | "rejected";
export declare const PRIORITY_RANK: Record<Priority, number>;
export interface ValueAnimateOptions {
    priority?: Priority;
    policy?: InterruptPolicy;
    /** Engine-level tick class; defaults from priority. */
    tickPriority?: TaskPriority;
}
/** Shared arbitration statistics (exposed in telemetry/DevTools). */
export declare const arbitrationStats: {
    acquisitions: number;
    interruptions: number;
    rejections: number;
    queued: number;
    additive: number;
};
export declare class ValueAnimation {
    readonly id: number;
    state: AnimationState;
    readonly finished: Promise<AnimationOutcome>;
    gen: Generator;
    readonly priority: Priority;
    readonly spec: AnimationSpec;
    readonly to: number;
    /** Where the animation started (used by `reverse()` for physical animations). */
    origin: number;
    rate: number;
    private anchorTime;
    private anchorElapsed;
    private resolveFn;
    /** Set by additive layers: current offset contribution. */
    offset: number;
    readonly additive: boolean;
    owner: MotionValue | null;
    constructor(spec: AnimationSpec, gen: Generator, to: number, priority: Priority, additive: boolean);
    start(time: number): void;
    elapsed(time: number): number;
    private reanchor;
    pause(): void;
    play(): void;
    setRate(rate: number): void;
    /** Seeks to `seconds` of elapsed animation time. */
    seek(seconds: number): void;
    /**
     * Reverses: time-based animations play backwards from where they are; physical
     * animations retarget to their origin carrying the current velocity (no jump).
     */
    reverse(): void;
    /** Jumps to the final value. */
    complete(): void;
    cancel(): void;
    /** @internal */
    settle(outcome: AnimationOutcome): void;
}
export interface MotionValueOptions {
    min?: number;
    max?: number;
    /** Debug name shown in DevTools. */
    name?: string;
}
type ChangeListener = (value: number, velocity: number) => void;
export declare class MotionValue implements Tickable {
    readonly id: number;
    readonly engine: Engine;
    name: string;
    private value;
    private vel;
    private owner;
    private queue;
    private layers;
    private listeners;
    private eventListeners;
    min: number;
    max: number;
    private destroyed;
    /** When set, rendering of this value is delegated (e.g. to the compositor). */
    delegated: boolean;
    constructor(initial: number, engine?: Engine, opts?: MotionValueOptions);
    get tickPriority(): TaskPriority;
    get(): number;
    /** Base value without additive layers. */
    getBase(): number;
    get velocity(): number;
    get isAnimating(): boolean;
    get currentAnimation(): ValueAnimation | null;
    /** Sets the value immediately (cancelling the owner) and records `velocity`. */
    set(value: number, velocity?: number): void;
    /** Updates the value while keeping the current owner (used by gesture tracking). */
    jump(value: number, velocity?: number): void;
    animate(to: number, spec: AnimationSpec, opts?: ValueAnimateOptions): ValueAnimation;
    /** Stops all animation at the current value. */
    stop(): void;
    /** @internal */
    cancelAnimation(anim: ValueAnimation, outcome: AnimationOutcome): void;
    private promote;
    /** @internal Samples the owner at `time` and writes value/velocity. */
    applyOwnerSample(time: number): boolean;
    tick(time: number): boolean;
    on(event: "change", cb: ChangeListener): () => void;
    on(event: "start" | "complete" | "interrupt" | "cancel", cb: (a: ValueAnimation) => void): () => void;
    private fire;
    private notify;
    get listenerCount(): number;
    /** Releases all resources; further `animate` calls throw. */
    destroy(): void;
}
/** Convenience factory. */
export declare function motionValue(initial: number, opts?: MotionValueOptions & {
    engine?: Engine;
}): MotionValue;
export {};
