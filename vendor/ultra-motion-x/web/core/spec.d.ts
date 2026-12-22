import { type EasingInput } from "../math/easing.ts";
import { type SpringParams } from "../math/spring.ts";
import type { MotionDNA, SpringTokenName } from "../tokens/dna.ts";
import type { AnimationSpec } from "./generator.ts";
export interface TransitionOptions {
    type?: "spring" | "tween" | "keyframes" | "decay" | "inertia" | "instant";
    /** ms */
    duration?: number;
    /** ms */
    delay?: number;
    ease?: EasingInput | EasingInput[];
    /** Spring token (`snappy`, `standard`, `gentle`, `bouncy`) or explicit parameters. */
    spring?: SpringTokenName | Partial<SpringParams>;
    stiffness?: number;
    damping?: number;
    mass?: number;
    /** Perceptual spring: period in seconds. */
    response?: number;
    dampingRatio?: number;
    /** -1..1 with `duration` (ms) for duration-based springs. */
    bounce?: number;
    restDelta?: number;
    restSpeed?: number;
    /** Stop at the first target crossing. */
    clamp?: boolean;
    /** Initial velocity override (units/s). */
    velocity?: number;
    /** Keyframe offsets 0..1. */
    times?: number[];
    /** Decay/inertia time constant (ms). */
    timeConstant?: number;
    min?: number;
    max?: number;
    snapTo?: number[];
    bounceStiffness?: number;
    bounceDamping?: number;
}
export declare function resolveSpring(opts: TransitionOptions, dna: MotionDNA): SpringParams;
/** Resolves a transition for a single scalar. `keyframeCount > 1` selects keyframes. */
export declare function resolveSpec(opts: TransitionOptions, dna: MotionDNA, keyframeValues?: number[]): AnimationSpec;
