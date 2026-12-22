/**
 * Motion Orchestration: timelines (scrubbable, stateless sampling), sequences, parallel
 * groups, barriers, collective cancellation and cross-component choreography.
 */
import { type Engine, type Tickable } from "../core/engine.ts";
import type { AnimationOutcome, MotionValue } from "../core/motion-value.ts";
import type { TaskPriority } from "../core/scheduler.ts";
import { type TransitionOptions } from "../core/spec.ts";
import { type AnimationControls, type StaggerFn } from "../dom/animate.ts";
/** Position: ms number (absolute), "+=ms" after previous, "-=ms" overlap, "<" with previous,
 * "<+=ms", a label name, or "label+=ms". */
export type At = number | string;
export interface TimelineSegmentOptions extends TransitionOptions {
    at?: At;
    stagger?: number | StaggerFn;
}
export type TimelineSegment = [
    Element | string | ArrayLike<Element> | MotionValue,
    Record<string, number | string | Array<number | string>> | number,
    TimelineSegmentOptions?
] | {
    label: string;
    at?: At;
};
export interface TimelineOptions {
    engine?: Engine;
    /** Extra plays (Infinity loops). */
    repeat?: number;
    repeatType?: "loop" | "reverse";
    autoplay?: boolean;
    onUpdate?: (timeMs: number) => void;
    onComplete?: () => void;
}
export declare class Timeline implements Tickable {
    readonly engine: Engine;
    readonly tickPriority: TaskPriority;
    readonly labels: Map<string, number>;
    private tracks;
    /** Total duration in seconds. */
    duration: number;
    /** Current time within one iteration (s). */
    private t;
    private iteration;
    private lastTime;
    rate: number;
    private playing;
    private opts;
    private resolveFinished;
    finished: Promise<AnimationOutcome>;
    constructor(segments: TimelineSegment[], opts?: TimelineOptions);
    private build;
    private track;
    private valueAt;
    /** Applies the timeline state at time `t` (s) to every value. Pure: order-independent. */
    render(t: number): void;
    get currentTime(): number;
    /** Seek to `ms` (exact, renders immediately). */
    seek(ms: number): void;
    /** Steps by `frames` at `hz` (frame-by-frame inspection). */
    step(frames?: number, hz?: number): void;
    play(): void;
    pause(): void;
    reverse(): void;
    cancel(): void;
    get isPlaying(): boolean;
    tick(time: number): boolean;
}
export declare function timeline(segments: TimelineSegment[], opts?: TimelineOptions): Timeline;
type Step = () => PromiseLike<unknown> | AnimationControls | undefined | void;
/** Coordinates many animations: collective cancel/pause/resume and completion barrier. */
export declare class MotionGroup {
    private members;
    add<T extends AnimationControls | Timeline>(c: T): T;
    cancelAll(): void;
    pauseAll(): void;
    playAll(): void;
    get size(): number;
    /** Barrier: resolves when every current member settled. */
    settled(): Promise<void>;
}
/** Runs steps one after another (each step may return controls or a promise). */
export declare function sequence(...steps: Step[]): Promise<void>;
/** Runs steps concurrently and waits for all (barrier). */
export declare function parallel(...steps: Step[]): Promise<void>;
/** Waits for the first step to settle (race barrier). */
export declare function race(...steps: Step[]): Promise<void>;
export interface ChoreographyPhase {
    /** Name of the phase (for debugging / DevTools). */
    name: string;
    run: Step;
    /** Start relative to previous phase start (ms); default: after it finishes. */
    offset?: number;
    /** Only run when the predicate is true (conditional animation). */
    when?: () => boolean;
}
/**
 * Choreography across components: phases run in order, optionally overlapping by `offset`,
 * with conditional phases. Returns a handle that cancels pending phases.
 */
export declare function choreograph(phases: ChoreographyPhase[]): {
    finished: Promise<void>;
    cancel(): void;
};
export {};
