/**
 * Ultra Motion Runtime (web). One engine drives every animation of a document through a
 * single on-demand frame loop: no frame is requested while nothing moves.
 */
import { Accessibility, type ReducedMotionSetting } from "../a11y/accessibility.ts";
import { PowerMonitor } from "../adaptive/power.ts";
import { Telemetry, type TelemetryReport } from "../telemetry/telemetry.ts";
import { MotionDNA, type ProfileName } from "../tokens/dna.ts";
import { type FrameDriver } from "./driver.ts";
import { type FidelityConfig, FidelityController, type FidelityLevel, type FidelitySettings } from "./fidelity.ts";
import { RefreshEstimator } from "./refresh.ts";
import { FrameScheduler, type Phase, type ScheduleOptions, type TaskPriority } from "./scheduler.ts";
export interface Tickable {
    /** Ordering and deferral class. */
    readonly tickPriority: TaskPriority;
    /** Advances to engine `time` (s). Return `false` when inactive (it is then removed). */
    tick(time: number, dt: number): boolean;
}
export interface EngineOptions {
    driver?: FrameDriver;
    /** Longest frame delta (ms) applied in one step; longer stalls act as a pause. */
    maxDelta?: number;
    /** Deterministic mode: every frame advances exactly this many ms. */
    fixedStep?: number;
    profile?: ProfileName | MotionDNA;
    reducedMotion?: ReducedMotionSetting;
    maxIntensity?: number;
    fidelity?: Partial<FidelityConfig>;
    /** Fraction of the refresh interval the engine aims to stay within. */
    budgetFraction?: number;
    telemetry?: boolean | "detailed";
    /** Compositor (Web Animations API) offloading: "auto" (opacity-only), "always" or "never". */
    compositor?: "auto" | "always" | "never";
    /**
     * Compositor offload is skipped for animate() calls targeting more elements than this:
     * baking WAAPI keyframes costs main-thread time per element (measured ≈ 0.2 ms/element
     * in Chromium), which outweighs the benefit for large batches. Default 32.
     */
    compositorMaxElements?: number;
    /** Observe visibility / battery / compute pressure. Default true in browsers. */
    powerAware?: boolean;
    /** Expose the engine on `globalThis.__ULTRA_MOTION_X__` for DevTools. */
    devtoolsHook?: boolean;
}
export type EngineEvent = "frame" | "idle" | "fidelity" | "power" | "reducedmotion" | "warning" | "animation";
type Listener = (payload: unknown) => void;
export declare const nextId: () => number;
export declare class Engine {
    readonly id: number;
    readonly driver: FrameDriver;
    readonly scheduler: FrameScheduler;
    readonly telemetry: Telemetry;
    readonly fidelity: FidelityController;
    readonly refresh: RefreshEstimator;
    readonly a11y: Accessibility;
    readonly power: PowerMonitor;
    dna: MotionDNA;
    options: Required<Pick<EngineOptions, "maxDelta" | "budgetFraction" | "compositor" | "compositorMaxElements">> & EngineOptions;
    /** Engine time in seconds (sum of applied frame deltas). */
    time: number;
    /** Global time scale (DevTools slow motion / Studio playback). 1 = real time. */
    timeScale: number;
    frameCount: number;
    /** Number of live MotionValues (maintained by MotionValue). */
    valueCount: number;
    private readonly tickables;
    private frameHandle;
    private lastTimestamp;
    private suspended;
    private destroyed;
    private listeners;
    private frameStart;
    private powerPolicy;
    private inFrame;
    constructor(opts?: EngineOptions);
    get reducedMotion(): boolean;
    get fidelitySettings(): FidelitySettings;
    get activeCount(): number;
    get isIdle(): boolean;
    setProfile(profile: ProfileName | MotionDNA): void;
    setFidelity(level: FidelityLevel | null): void;
    add(t: Tickable): void;
    remove(t: Tickable): void;
    has(t: Tickable): boolean;
    read(fn: (budgetLeftMs: number) => void, opts?: ScheduleOptions): () => void;
    write(fn: (budgetLeftMs: number) => void, opts?: ScheduleOptions): () => void;
    schedule(phase: Phase, fn: (budgetLeftMs: number) => void, opts?: ScheduleOptions): () => void;
    /** Requests a frame if needed. */
    wake(): void;
    private readonly onFrame;
    /** Remaining budget (ms) in the current frame. */
    budgetLeft(): number;
    /** Runs one frame at presentation timestamp `ts` (ms). Public for custom drivers. */
    frame(ts: number): void;
    private runFrame;
    private applyPower;
    on(event: EngineEvent, cb: Listener): () => void;
    emit(event: EngineEvent, payload: unknown): void;
    warn(message: string, detail?: unknown): void;
    report(): TelemetryReport;
    /** Stops the loop, detaches observers and drops all work. */
    destroy(): void;
}
/** The shared engine (created lazily on first use). */
export declare function getEngine(): Engine;
/** Replaces the shared engine (e.g. to configure it before any animation starts). */
export declare function configureEngine(opts: EngineOptions): Engine;
export declare function createEngine(opts?: EngineOptions): Engine;
export {};
