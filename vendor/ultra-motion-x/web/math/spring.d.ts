/**
 * Closed-form damped harmonic oscillator — TypeScript implementation of the Ultra Motion X
 * spring specification (identical formulas to `engine/physics/src/spring.rs`, verified by
 * the cross-implementation conformance vectors in `tests/conformance`).
 *
 * The state is an exact function of elapsed time, so the trajectory does not depend on the
 * display refresh rate, and any instant can be queried (scrubbing, retargeting).
 */
export interface SpringParams {
    stiffness: number;
    damping: number;
    mass: number;
    /** Distance from target under which the spring may rest. */
    restDelta: number;
    /** Speed (units/s) under which the spring may rest. */
    restSpeed: number;
    /** Finish at the first target crossing (no overshoot). */
    clampOvershoot: boolean;
    /** Maximum number of target crossings; 0 = unlimited. */
    maxOscillations: number;
}
export declare const DEFAULT_SPRING: Readonly<SpringParams>;
export declare class MotionError extends Error {
    readonly code: string;
    constructor(code: string, message: string);
}
export declare function validateSpring(p: SpringParams): void;
/** Builds spring parameters from any supported parametrisation. */
export declare function springParams(input?: Partial<SpringParams> & {
    response?: number;
    dampingRatio?: number;
    duration?: number;
    bounce?: number;
}): SpringParams;
/** Perceptual parametrisation: response = undamped period (s), dampingRatio = ζ. */
export declare function fromResponse(response: number, dampingRatio: number): Pick<SpringParams, "stiffness" | "damping" | "mass">;
/** Designer parametrisation: duration (s) and bounce ∈ [-1, 1]. */
export declare function fromDurationBounce(duration: number, bounce: number): Pick<SpringParams, "stiffness" | "damping" | "mass">;
export declare const naturalFrequency: (p: Pick<SpringParams, "stiffness" | "mass">) => number;
export declare const dampingRatio: (p: Pick<SpringParams, "stiffness" | "damping" | "mass">) => number;
export interface SpringSample {
    value: number;
    velocity: number;
    done: boolean;
}
export declare class Spring {
    readonly params: SpringParams;
    readonly from: number;
    readonly to: number;
    readonly initialVelocity: number;
    readonly finishTime: number;
    private readonly sol;
    constructor(params: SpringParams, from: number, to: number, initialVelocity?: number);
    /** Displacement from target and velocity at time t (s), without completion logic. */
    displacement(t: number): [number, number];
    sample(t: number): SpringSample;
    /** New spring towards `to` starting from this spring's exact state at `t`. */
    retarget(t: number, to: number, params?: SpringParams): Spring;
    crossingTimes(limit: number): number[];
    private computeFinishTime;
    /** Earliest time after which the envelope of |x| and |v| stays under the rest thresholds. */
    private envelopeRestTime;
    /** Samples normalised progress for baking into CSS `linear()` (compositor path). */
    bakeProgress(count: number): number[];
}
