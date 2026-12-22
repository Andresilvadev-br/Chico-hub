import { type DecayParams } from "./decay.ts";
import { type SpringParams } from "./spring.ts";
export interface InertiaParams {
    decay: DecayParams;
    bounceSpring: SpringParams;
    min?: number;
    max?: number;
    snapPoints?: readonly number[];
}
export declare const defaultInertia: () => InertiaParams;
/** Piecewise-analytic inertia: decay → boundary spring (rubber band) or snap spring. */
export declare class Inertia {
    readonly target: number;
    readonly finishTime: number;
    private readonly phase;
    constructor(p: InertiaParams, from: number, velocity: number);
    sample(t: number): {
        value: number;
        velocity: number;
        done: boolean;
    };
}
