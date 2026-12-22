/**
 * Accessibility engine. The engine never imposes motion the user asked to reduce:
 * with `reducedMotion: "user"` the platform preference is followed live.
 */
import { REDUCED_MOTION_POLICY } from "../tokens/dna.ts";
export type ReducedMotionSetting = "user" | "always" | "never";
export interface AccessibilityOptions {
    reducedMotion: ReducedMotionSetting;
    /** Global multiplier on spatial intensity (parallax, depth, tilt), 0..1. */
    maxIntensity: number;
}
export declare class Accessibility {
    options: AccessibilityOptions;
    private systemReduced;
    private mql;
    private listeners;
    private readonly onMql;
    constructor(options?: Partial<AccessibilityOptions>);
    get reduced(): boolean;
    get policy(): typeof REDUCED_MOTION_POLICY;
    /** Whether a category of motion is allowed right now. */
    allows(kind: "spatial" | "parallax" | "particles" | "scale"): boolean;
    set(options: Partial<AccessibilityOptions>): void;
    /** For tests and hosts without matchMedia (e.g. native webviews bridging the OS flag). */
    setSystemPreference(reduced: boolean): void;
    onChange(cb: (reduced: boolean) => void): () => void;
    private emit;
    destroy(): void;
}
