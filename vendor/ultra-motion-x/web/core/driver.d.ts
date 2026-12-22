/** Frame drivers abstract the platform's frame callback so the engine can run in browsers,
 * workers, Node (SSR/tests) and deterministic replays. */
export interface FrameDriver {
    /** Monotonic time in milliseconds. */
    now(): number;
    request(cb: (timestamp: number) => void): unknown;
    cancel(handle: unknown): void;
    readonly kind: string;
}
/** requestAnimationFrame-based driver (browsers). Falls back to timers elsewhere. */
export declare function createDefaultDriver(): FrameDriver;
/** Deterministic driver: frames only happen when `step()` is called. */
export declare class ManualDriver implements FrameDriver {
    readonly kind = "manual";
    time: number;
    private pending;
    private nextId;
    private handles;
    now(): number;
    request(cb: (t: number) => void): number;
    cancel(h: unknown): void;
    get hasPendingFrame(): boolean;
    /** Advances time by `ms` and runs the pending frame callbacks. */
    step(ms?: number): void;
    /** Steps until idle or `maxFrames`. Returns frames executed. */
    run(ms?: number, maxFrames?: number): number;
}
