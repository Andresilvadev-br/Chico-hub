export declare function snapRate(raw: number): number;
/** Display refresh estimation from frame timestamps (mirror of umx-scheduler::refresh). */
export declare class RefreshEstimator {
    private readonly intervals;
    private last;
    hz: number;
    variable: boolean;
    changes: number;
    sample(timestamp: number): boolean;
    /** Seeds the estimate with a platform-reported rate (e.g. Electron's displayFrequency). */
    hint(hz: number): void;
    breakContinuity(): void;
    get intervalMs(): number;
    get hasEstimate(): boolean;
}
