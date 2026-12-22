/**
 * Frame Intelligence Telemetry. Collection is cheap by default (ring buffers of numbers);
 * `detailed` mode additionally records per-phase timings. Every metric carries provenance:
 * measured, estimated or unavailable — nothing is invented.
 */
import { distribution, estimated, measured, Ring, unavailable } from "../core/stats.js";
export const emptyCounters = () => ({
    animationsStarted: 0,
    animationsCompleted: 0,
    animationsInterrupted: 0,
    animationsCancelled: 0,
    animationsRejected: 0,
    writes: 0,
    redundantWritesSkipped: 0,
    tasksDeferred: 0,
    tasksDroppedObsolete: 0,
    decorativeSkipped: 0,
});
export class Telemetry {
    counters = emptyCounters();
    intervals;
    work;
    update;
    write;
    inputLatency;
    last = null;
    dropped = 0;
    frames = 0;
    expectedInterval = 1000 / 60;
    detailed;
    pendingInputs = [];
    constructor(window = 240, detailed = false) {
        this.intervals = new Ring(window);
        this.work = new Ring(window);
        this.update = new Ring(window);
        this.write = new Ring(window);
        this.inputLatency = new Ring(64);
        this.detailed = detailed;
    }
    /** Records an input event timestamp (event.timeStamp, same clock as rAF) so the next
     * frame can measure input → frame-start latency. This is *not* display latency. */
    noteInput(eventTimeStamp) {
        if (Number.isFinite(eventTimeStamp) && eventTimeStamp > 0)
            this.pendingInputs.push(eventTimeStamp);
    }
    record(timestamp, workMs, updateMs, writeMs) {
        if (this.last !== null) {
            const iv = timestamp - this.last;
            if (iv > 0 && iv < 1000) {
                this.intervals.push(iv);
                if (iv > this.expectedInterval * 1.5)
                    this.dropped += Math.max(0, Math.round(iv / this.expectedInterval) - 1);
            }
        }
        this.last = timestamp;
        this.work.push(workMs);
        if (this.detailed) {
            if (updateMs !== undefined)
                this.update.push(updateMs);
            if (writeMs !== undefined)
                this.write.push(writeMs);
        }
        for (const t of this.pendingInputs) {
            const d = timestamp - t;
            if (d >= 0 && d < 1000)
                this.inputLatency.push(d);
        }
        this.pendingInputs.length = 0;
        this.frames++;
    }
    markIdle() {
        this.last = null;
    }
    reset() {
        this.intervals.clear();
        this.work.clear();
        this.update.clear();
        this.write.clear();
        this.inputLatency.clear();
        this.dropped = 0;
        this.frames = 0;
        this.last = null;
        Object.assign(this.counters, emptyCounters());
    }
    report(extra) {
        const iv = this.intervals.values();
        const fi = distribution(iv);
        const mem = globalThis.performance?.memory;
        const regular = iv.length
            ? measured(iv.filter((x) => Math.abs(x / this.expectedInterval - 1) <= 0.25).length / iv.length)
            : unavailable();
        return {
            frames: this.frames,
            frameInterval: fi,
            engineWork: distribution(this.work.values()),
            phaseUpdate: this.detailed ? distribution(this.update.values()) : null,
            phaseWrite: this.detailed ? distribution(this.write.values()) : null,
            inputToFrame: this.inputLatency.length ? distribution(this.inputLatency.values()) : null,
            estimatedFps: fi.p50 > 0 ? estimated(1000 / fi.p50) : unavailable(),
            droppedFrames: iv.length ? estimated(this.dropped) : unavailable(),
            regularity: regular,
            refreshHz: extra.hasRefreshEstimate ? estimated(extra.refreshHz ?? 60) : unavailable(),
            // Whole-page JS heap (Chromium only); the engine's own share is not separable.
            memory: mem ? measured(mem.usedJSHeapSize) : unavailable(),
            activeAnimations: extra.activeAnimations,
            activeValues: extra.activeValues,
            fidelityLevel: extra.fidelityLevel,
            counters: { ...this.counters },
            expectedIntervalMs: this.expectedInterval,
            detailed: this.detailed,
            timestamp: Date.now(),
        };
    }
}
/** Relative regressions (lower is better) between two reports. */
export function compareReports(base, cur, tolerance = 0.1) {
    const pairs = [
        ["frameInterval.p95", base.frameInterval.p95, cur.frameInterval.p95],
        ["frameInterval.p99", base.frameInterval.p99, cur.frameInterval.p99],
        ["engineWork.p50", base.engineWork.p50, cur.engineWork.p50],
        ["engineWork.p95", base.engineWork.p95, cur.engineWork.p95],
    ];
    return pairs
        .filter(([, b, c]) => b > 0 && (c - b) / b > tolerance)
        .map(([metric, baseline, current]) => ({ metric, baseline, current, change: (current - baseline) / baseline }));
}
