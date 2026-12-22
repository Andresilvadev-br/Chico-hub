/**
 * Reactive Intelligence (Neural Motion Intelligence layer). Version 1 uses lightweight,
 * verifiable statistics — no generative AI and no model runs per frame. The module
 * interface accepts optional learned modules later; their output is the same bounded
 * profile adjustment, applied only between interactions.
 */
import type { Engine } from "../core/engine.ts";
import { MotionDNA } from "../tokens/dna.ts";
export interface InteractionSample {
    kind: "press" | "drag" | "cancel" | "key" | "scroll";
    time: number;
    /** Optional measured value (e.g. release speed). */
    value?: number;
}
/** A pluggable intelligence module. `suggest` returns a speed factor in (0, 1] or null. */
export interface IntelligenceModule {
    readonly name: string;
    observe(sample: InteractionSample): void;
    suggest(): {
        speed?: number;
        softness?: number;
    } | null;
}
/** Users interacting rapidly get shorter motion (never longer than the profile). */
export declare class TempoModule implements IntelligenceModule {
    readonly name = "tempo";
    private times;
    observe(s: InteractionSample): void;
    suggest(): {
        speed: number;
    } | null;
}
/** Frequent gesture cancellations suggest the motion feels too aggressive: soften springs. */
export declare class CancellationModule implements IntelligenceModule {
    readonly name = "cancellations";
    private recent;
    observe(s: InteractionSample): void;
    suggest(): {
        softness: number;
    } | null;
}
export interface IntelligenceOptions {
    modules?: IntelligenceModule[];
    /** Minimum relative change before the profile is updated (hysteresis). */
    threshold?: number;
}
export declare class MotionIntelligence {
    readonly engine: Engine;
    readonly modules: IntelligenceModule[];
    private base;
    private applied;
    private threshold;
    private disposers;
    constructor(engine: Engine, opts?: IntelligenceOptions);
    /** Listens to document input (no data leaves the page). */
    attach(target?: EventTarget): this;
    observe(sample: InteractionSample): void;
    get adjustment(): {
        speed: number;
        softness: number;
    };
    /** Recomputes the adapted profile; applied only when the engine is idle. */
    private update;
    /** Restores the original profile and stops observing. */
    detach(): void;
}
/** Derives a profile: durations and spring responses × speed; damping ratios + softness. */
export declare function adaptProfile(base: MotionDNA, speed: number, softness?: number): MotionDNA;
