/**
 * Thermal & power awareness. Only platform-reported signals are used; when an API is not
 * available the signal stays `undefined` and imposes no restriction. Temperatures and
 * power draw are never fabricated — browsers do not expose them.
 */
import type { FidelityLevel } from "../core/fidelity.ts";
export type Pressure = "nominal" | "fair" | "serious" | "critical";
export interface PowerSignals {
    visible?: boolean;
    focused?: boolean;
    batteryLevel?: number;
    charging?: boolean;
    saveData?: boolean;
    pressure?: Pressure;
}
export interface PowerPolicy {
    suspend: boolean;
    pauseDecorative: boolean;
    maxFidelity: FidelityLevel;
    decorativeHz: number | null;
    reasons: string[];
}
export declare function powerPolicy(s: PowerSignals): PowerPolicy;
/** Observes the signals the current platform actually provides. */
export declare class PowerMonitor {
    signals: PowerSignals;
    private listeners;
    private cleanups;
    start(): void;
    update(partial: PowerSignals): void;
    get policy(): PowerPolicy;
    onChange(cb: (p: PowerPolicy) => void): () => void;
    stop(): void;
}
