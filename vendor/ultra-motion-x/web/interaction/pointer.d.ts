/**
 * Pointer tracking shared by all gestures: coalesced events, per-pointer velocity
 * (least squares over 100 ms), pointer capture, cancellation and multi-touch.
 */
import { VelocityTracker } from "../math/gesture.ts";
export interface PointerPoint {
    id: number;
    x: number;
    y: number;
    startX: number;
    startY: number;
    startTime: number;
    type: string;
    vx: VelocityTracker;
    vy: VelocityTracker;
    lastTime: number;
}
export interface PointerTrackerOptions {
    /** Capture the pointer on down (keeps receiving moves outside the element). */
    capture?: boolean;
    /** Mouse buttons accepted (bitmask of `event.button` values), default primary only. */
    buttons?: number[];
    onDown?: (p: PointerPoint, e: PointerEvent, all: Map<number, PointerPoint>) => boolean | void;
    onMove?: (p: PointerPoint, e: PointerEvent, all: Map<number, PointerPoint>) => void;
    onUp?: (p: PointerPoint, e: PointerEvent, all: Map<number, PointerPoint>) => void;
    onCancel?: (p: PointerPoint, e: Event | null, all: Map<number, PointerPoint>) => void;
    onInput?: (timeStamp: number) => void;
}
export declare class PointerTracker {
    readonly el: HTMLElement;
    readonly pointers: Map<number, PointerPoint>;
    private opts;
    private disposers;
    constructor(el: HTMLElement, opts: PointerTrackerOptions);
    private listen;
    private readonly down;
    private detachGlobal;
    private readonly move;
    private readonly up;
    private readonly cancel;
    /** Escape cancels an in-flight gesture (keyboard users can always back out). */
    private readonly key;
    private release;
    /** Velocity (px/s) of a pointer at time `now` (s). */
    static velocity(p: PointerPoint, now?: number): {
        x: number;
        y: number;
    };
    destroy(): void;
}
