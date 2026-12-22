/**
 * Draggable elements with direct manipulation, rubber-banded bounds, momentum (inertia),
 * snap points, magnetic snapping, axis locking, keyboard support and gesture → animation
 * continuity (the release velocity becomes the initial velocity of the settle animation).
 */
import { type Engine } from "../core/engine.ts";
import type { MotionValue } from "../core/motion-value.ts";
import { type Intent } from "../math/gesture.ts";
export interface Bounds {
    left?: number;
    right?: number;
    top?: number;
    bottom?: number;
}
export interface DragInfo {
    x: number;
    y: number;
    vx: number;
    vy: number;
    intent: Intent;
}
export interface DragOptions {
    engine?: Engine;
    axis?: "x" | "y" | "both";
    /** Pixel bounds relative to the starting transform, or an element to stay within. */
    bounds?: Bounds | HTMLElement | "parent";
    /** 0 = hard stop, 1 = free; default from Motion DNA elasticity. */
    elastic?: number;
    momentum?: boolean;
    /** Snap targets per axis (px). */
    snapX?: number[];
    snapY?: number[];
    /** Minimum movement (px) before a drag starts (keeps clicks working). */
    threshold?: number;
    /** Arrow-key step (px) for keyboard dragging; 0 disables. */
    keyboardStep?: number;
    disabled?: boolean;
    onStart?: (info: DragInfo) => void;
    onMove?: (info: DragInfo) => void;
    onEnd?: (info: DragInfo) => void;
}
export interface DragController {
    readonly x: MotionValue;
    readonly y: MotionValue;
    readonly dragging: boolean;
    setDisabled(disabled: boolean): void;
    /** Animate to a position (respects bounds). */
    moveTo(x: number, y: number): void;
    destroy(): void;
}
export declare function drag(el: HTMLElement, opts?: DragOptions): DragController;
