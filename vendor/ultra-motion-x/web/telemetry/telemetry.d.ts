/**
 * Frame Intelligence Telemetry. Collection is cheap by default (ring buffers of numbers);
 * `detailed` mode additionally records per-phase timings. Every metric carries provenance:
 * measured, estimated or unavailable — nothing is invented.
 */
import { type Distribution, type Metric, Ring } from "../core/stats.ts";
export interface Counters {
    animationsStarted: number;
    animationsCompleted: number;
    animationsInterrupted: number;
    animationsCancelled: number;
    animationsRejected: number;
    writes: number;
    redundantWritesSkipped: number;
    tasksDeferred: number;
    tasksDroppedObsolete: number;
    decorativeSkipped: number;
}
export declare const emptyCounters: () => Counters;
export interface TelemetryReport {
    frames: number;
    frameInterval: Distribution;
    engineWork: Distribution;
    phaseUpdate: Distribution | null;
    phaseWrite: Distribution | null;
    inputToFrame: Distribution | null;
    estimatedFps: Metric;
    droppedFrames: Metric;
    regularity: Metric;
    refreshHz: Metric;
    memory: Metric;
    activeAnimations: number;
    activeValues: number;
    fidelityLevel: number;
    counters: Counters;
    expectedIntervalMs: number;
    detailed: boolean;
    timestamp: number;
}
export declare class Telemetry {
    readonly counters: Counters;
    readonly intervals: Ring;
    private readonly work;
    private readonly update;
    private readonly write;
    private readonly inputLatency;
    private last;
    private dropped;
    frames: number;
    expectedInterval: number;
    detailed: boolean;
    private pendingInputs;
    constructor(window?: number, detailed?: boolean);
    /** Records an input event timestamp (event.timeStamp, same clock as rAF) so the next
     * frame can measure input → frame-start latency. This is *not* display latency. */
    noteInput(eventTimeStamp: number): void;
    record(timestamp: number, workMs: number, updateMs?: number, writeMs?: number): void;
    markIdle(): void;
    reset(): void;
    report(extra: {
        refreshHz?: number;
        hasRefreshEstimate?: boolean;
        activeAnimations: number;
        activeValues: number;
        fidelityLevel: number;
    }): TelemetryReport;
}
/** Relative regressions (lower is better) between two reports. */
export declare function compareReports(base: TelemetryReport, cur: TelemetryReport, tolerance?: number): Array<{
    metric: string;
    baseline: number;
    current: number;
    change: number;
}>;
