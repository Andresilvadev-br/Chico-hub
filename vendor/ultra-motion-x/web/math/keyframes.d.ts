import { type Easing, type EasingFn } from "./easing.ts";
export interface KeyframesSpec {
    values: number[];
    /** Offsets in [0, 1], non-decreasing. Omitted = evenly spaced. */
    offsets?: number[];
    /** One easing for all segments or one per segment. */
    easings?: Array<Easing | EasingFn>;
}
export declare class Keyframes {
    readonly values: number[];
    readonly offsets: number[];
    readonly easings: Array<Easing | EasingFn>;
    constructor(spec: KeyframesSpec);
    /** [value, d(value)/d(progress)] at linear progress p. */
    sample(p: number): [number, number];
}
