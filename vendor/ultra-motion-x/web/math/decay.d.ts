export interface DecayParams {
    /** Time constant τ (s). */
    timeConstant: number;
    /** Speed (units/s) under which the motion finishes. */
    restSpeed: number;
}
export declare const DEFAULT_DECAY: Readonly<DecayParams>;
export declare function decayFromRate(rate: number): DecayParams;
/** Exponential momentum decay: v(t) = v0·e^(−t/τ), x(t) = x0 + v0·τ·(1 − e^(−t/τ)). */
export declare class Decay {
    readonly params: DecayParams;
    readonly from: number;
    readonly velocity: number;
    readonly finishTime: number;
    constructor(params: DecayParams, from: number, velocity: number);
    get projectedEnd(): number;
    sample(t: number): {
        value: number;
        velocity: number;
        done: boolean;
    };
    timeToReach(x: number): number | null;
}
