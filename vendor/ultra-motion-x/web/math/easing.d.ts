export type EasingFn = (p: number) => number;
export type Easing = {
    type: "linear";
} | {
    type: "cubicBezier";
    x1: number;
    y1: number;
    x2: number;
    y2: number;
} | {
    type: "steps";
    count: number;
    jumpStart: boolean;
} | {
    type: "points";
    values: number[];
};
/** Accepted easing inputs throughout the public API. */
export type EasingInput = EasingName | [number, number, number, number] | Easing | EasingFn;
export type EasingName = "linear" | "ease" | "easeIn" | "easeOut" | "easeInOut" | "standard" | "emphasized" | "decelerate" | "accelerate" | "backOut" | "backIn" | "circOut" | "expoOut" | "stepEnd" | "stepStart";
export declare function cubicBezier(x1: number, y1: number, x2: number, y2: number): Easing;
export declare function namedEasing(name: string): Easing | null;
export declare function validateEasing(e: Easing): void;
/** Normalises any easing input. Functions are wrapped as opaque (not serialisable). */
export declare function resolveEasing(input: EasingInput | undefined, fallback?: Easing): Easing | EasingFn;
export declare function applyEasing(e: Easing | EasingFn, p: number): number;
export declare function easingDerivative(e: Easing | EasingFn, p: number): number;
/** CSS easing string; `null` for JS functions (no CSS equivalent). */
export declare function easingToCss(e: Easing | EasingFn): string | null;
