/** Telemetry primitives (mirror of umx-telemetry). */
export type Provenance = "measured" | "estimated" | "unavailable";
export interface Metric {
    value: number;
    provenance: Provenance;
}
export declare const measured: (value: number) => Metric;
export declare const estimated: (value: number) => Metric;
export declare const unavailable: () => Metric;
export declare class Ring {
    private readonly data;
    private head;
    private n;
    constructor(capacity: number);
    push(v: number): void;
    get length(): number;
    clear(): void;
    values(): number[];
    last(): number | undefined;
}
export declare function percentile(values: readonly number[], q: number): number;
export interface Distribution {
    count: number;
    mean: number;
    min: number;
    max: number;
    stddev: number;
    p50: number;
    p95: number;
    p99: number;
}
export declare function distribution(values: readonly number[]): Distribution;
