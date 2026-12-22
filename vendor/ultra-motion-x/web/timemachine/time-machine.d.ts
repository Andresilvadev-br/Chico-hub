/**
 * Motion Time Machine: records motion sessions (frames, animated values, animation events
 * and coarse input events), plays them back frame by frame, compares runs and detects
 * inconsistencies. Recordings contain no text content, form values or element contents —
 * only property names, numbers and element descriptors (`tag#id`).
 */
import { type Engine } from "../core/engine.ts";
import type { MotionValue } from "../core/motion-value.ts";
export interface RecordedFrame {
    t: number;
    dt: number;
    values: Record<string, [number, number]>;
}
export interface RecordedEvent {
    t: number;
    kind: string;
    value?: string;
    detail?: Record<string, number | string>;
}
export interface Recording {
    format: "umx-recording/1";
    createdAt: string;
    meta: Record<string, string | number>;
    frames: RecordedFrame[];
    events: RecordedEvent[];
}
export interface RecorderOptions {
    /** Maximum frames kept (ring buffer). */
    maxFrames?: number;
    /** Record pointer/keyboard events (type, time and coordinates only). */
    inputs?: boolean;
    /** Restrict to values whose name matches. */
    filter?: (name: string) => boolean;
}
export declare class MotionRecorder {
    readonly engine: Engine;
    private frames;
    private events;
    private tracked;
    private disposers;
    private opts;
    private lastTime;
    recording: boolean;
    constructor(engine: Engine, opts?: RecorderOptions);
    track(mv: MotionValue): void;
    start(): void;
    stop(meta?: Record<string, string | number>): Recording;
}
/** Frame-by-frame playback of a recording onto live values (matched by name). */
export declare class MotionPlayer {
    readonly recording: Recording;
    index: number;
    private targets;
    constructor(recording: Recording);
    bind(mv: MotionValue, name?: string): void;
    get length(): number;
    seek(index: number): RecordedFrame | undefined;
    step(delta?: number): RecordedFrame | undefined;
    /** Time series of one value (for property-evolution charts). */
    series(name: string): Array<{
        t: number;
        value: number;
        velocity: number;
    }>;
    eventsBetween(t0: number, t1: number): RecordedEvent[];
}
export interface Anomaly {
    kind: "discontinuity" | "non-finite" | "conflict";
    value: string;
    t: number;
    detail: string;
}
/**
 * Detects jumps (displacement far larger than velocity·dt allows), non-finite values and
 * rapid ownership churn (many interruptions of one value within 100 ms).
 */
export declare function detectAnomalies(rec: Recording, opts?: {
    jumpFactor?: number;
    minJump?: number;
}): Anomaly[];
/** Compares two recordings value-by-value at matching times (nearest frame). */
export declare function compareRecordings(a: Recording, b: Recording): Record<string, {
    maxDiff: number;
    at: number;
}>;
export interface ScenarioStep {
    /** ms from scenario start */
    at: number;
    run: (engine: Engine) => void;
}
/**
 * Re-runs a scripted scenario deterministically at a given refresh rate with a manual
 * driver (no DOM needed) — the basis for motion regression tests.
 */
export declare function replayScenario(setup: (engine: Engine) => MotionValue[], steps: ScenarioStep[], opts?: {
    hz?: number;
    durationMs?: number;
}): Recording;
