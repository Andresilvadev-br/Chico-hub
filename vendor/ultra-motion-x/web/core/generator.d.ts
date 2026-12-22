import { type DecayParams } from "../math/decay.ts";
import { type Easing, type EasingFn } from "../math/easing.ts";
import { type InertiaParams } from "../math/inertia.ts";
import { type KeyframesSpec } from "../math/keyframes.ts";
import { type SpringParams } from "../math/spring.ts";
/** Declarative animation description. Times are in **seconds** (the DOM API uses ms). */
export type AnimationSpec = {
    type: "tween";
    duration: number;
    easing: Easing | EasingFn;
    delay?: number;
} | {
    type: "spring";
    spring: SpringParams;
    delay?: number;
} | {
    type: "decay";
    decay: DecayParams;
} | {
    type: "inertia";
    inertia: InertiaParams;
} | {
    type: "keyframes";
    keyframes: KeyframesSpec;
    duration: number;
    delay?: number;
} | {
    type: "instant";
};
export interface Sample {
    value: number;
    velocity: number;
    done: boolean;
}
export declare const preservesVelocity: (s: AnimationSpec) => boolean;
/** A pure, scrubbable curve for one scalar (mirrors `umx_core::Generator`). */
export declare class Generator {
    readonly spec: AnimationSpec;
    readonly from: number;
    readonly delay: number;
    readonly duration: number;
    readonly target: number;
    private readonly impl;
    constructor(spec: AnimationSpec, from: number, to: number, velocity?: number);
    sample(t: number): Sample;
    /** New generator starting at this generator's state at `t` (velocity carried for physics). */
    retarget(t: number, spec: AnimationSpec, to: number): Generator;
}
