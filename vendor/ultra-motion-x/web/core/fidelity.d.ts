/** Adaptive Fidelity controller (mirror of umx-scheduler::fidelity) with hysteresis. */
export type FidelityLevel = 0 | 1 | 2 | 3 | 4;
export interface FidelityConfig {
    min: FidelityLevel;
    max: FidelityLevel;
    initial: FidelityLevel;
    smoothing: number;
    downgradeThreshold: number;
    upgradeThreshold: number;
    upgradeAfter: number;
    cooldown: number;
    locked: boolean;
}
export declare const DEFAULT_FIDELITY: Readonly<FidelityConfig>;
export interface FidelitySettings {
    level: FidelityLevel;
    particles: number;
    blur: number;
    effectResolution: number;
    maxDecorativeLayers: number;
    /** Decorative work runs every N-th frame (0 = never). */
    decorativeFrameDivisor: number;
    shadows: boolean;
    lighting: boolean;
    shaders: boolean;
}
export declare const fidelitySettings: (level: FidelityLevel) => FidelitySettings;
export interface FidelityChange {
    from: FidelityLevel;
    to: FidelityLevel;
    reason: "load" | "recovered" | "ceiling" | "manual";
}
export declare class FidelityController {
    config: FidelityConfig;
    level: FidelityLevel;
    missRate: number;
    private stable;
    private cooldown;
    private penalty;
    private sinceUpgrade;
    private sinceFailure;
    private ceiling;
    readonly history: FidelityChange[];
    constructor(config?: Partial<FidelityConfig>);
    get settings(): FidelitySettings;
    private get effectiveMax();
    setCeiling(c: FidelityLevel): FidelityChange | null;
    setManual(level: FidelityLevel | null): FidelityChange | null;
    private change;
    observe(missed: boolean): FidelityChange | null;
}
