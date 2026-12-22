/** Gesture math: velocity tracking, rubber banding, snap selection, magnetism. */
export declare const VELOCITY_HORIZON = 0.1;
export declare const STOP_THRESHOLD = 0.04;
/** Weighted least-squares velocity estimator over the last 100 ms (times in seconds). */
export declare class VelocityTracker {
    private readonly t;
    private readonly x;
    private len;
    private head;
    reset(): void;
    add(time: number, position: number): void;
    velocity(now: number): number;
}
export declare function rubberBand(overshoot: number, dimension: number, coefficient?: number): number;
export declare function rubberBandClamp(value: number, min: number, max: number, dimension: number, coefficient?: number): number;
export declare function selectSnapPoint(projected: number, points: readonly number[]): number | null;
export declare function magneticOffset(distance: number, radius: number, strength: number): number;
export declare function magneticOffset2D(dx: number, dy: number, radius: number, strength: number): [number, number];
export type Intent = "tap" | "longPress" | "drag" | "swipe" | "cancel";
export interface IntentThresholds {
    dragDistance: number;
    longPress: number;
    swipeSpeed: number;
}
export declare const DEFAULT_INTENT: Readonly<IntentThresholds>;
export declare function classifyIntent(distance: number, duration: number, releaseSpeed: number, cancelled: boolean, th?: IntentThresholds): Intent;
