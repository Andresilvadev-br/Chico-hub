/**
 * Motion Autotuning: measures, diagnoses and proposes configuration changes. Nothing is
 * applied without `approve()`; approved settings are stored locally (localStorage when
 * available) and nothing is sent anywhere.
 */
import type { Engine } from "../core/engine.ts";
import type { FidelityLevel } from "../core/fidelity.ts";
import type { TelemetryReport } from "../telemetry/telemetry.ts";
export interface TuningConfig {
    initialFidelity: FidelityLevel;
    compositor: "auto" | "always" | "never";
    budgetFraction: number;
}
export interface Recommendation {
    id: string;
    severity: "info" | "suggestion" | "warning";
    message: string;
    change?: Partial<TuningConfig>;
    evidence: Record<string, number>;
}
export declare function diagnose(report: TelemetryReport, config: TuningConfig): Recommendation[];
/** Lower is better: weighted p95/p99 frame interval and engine work. */
export declare function score(r: TelemetryReport): number;
export declare class MotionAutotuner {
    readonly engine: Engine;
    readonly storageKey: string;
    private samples;
    constructor(engine: Engine, appId?: string);
    get current(): TuningConfig;
    /** Records the engine's current telemetry under the current configuration. */
    capture(): TelemetryReport;
    recommendations(): Recommendation[];
    /** Compares captured configurations; returns the best by `score`. */
    best(): {
        config: TuningConfig;
        score: number;
    } | null;
    /** Applies a configuration (between interactions, never mid-animation). */
    apply(change: Partial<TuningConfig>): Promise<void>;
    /** Persists an approved configuration locally. */
    approve(config?: TuningConfig): void;
    loadApproved(): TuningConfig | null;
}
