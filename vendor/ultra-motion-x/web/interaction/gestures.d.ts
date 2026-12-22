/**
 * Gesture recognition with intent classification: tap, double tap, long press, pan, swipe,
 * pinch/rotate (two pointers) and normalised wheel/trackpad input.
 */
import { type Engine } from "../core/engine.ts";
import { type IntentThresholds } from "../math/gesture.ts";
export interface PanInfo {
    dx: number;
    dy: number;
    vx: number;
    vy: number;
    x: number;
    y: number;
}
export interface GestureHandlers {
    onTap?: (e: {
        x: number;
        y: number;
    }) => void;
    onDoubleTap?: (e: {
        x: number;
        y: number;
    }) => void;
    onLongPress?: (e: {
        x: number;
        y: number;
    }) => void;
    onPanStart?: (i: PanInfo) => void;
    onPan?: (i: PanInfo) => void;
    onPanEnd?: (i: PanInfo) => void;
    onSwipe?: (e: {
        direction: "left" | "right" | "up" | "down";
        velocity: number;
    }) => void;
    onPinch?: (e: {
        scale: number;
        rotation: number;
        cx: number;
        cy: number;
    }) => void;
    onPinchEnd?: (e: {
        scale: number;
        rotation: number;
    }) => void;
    onWheel?: (e: {
        dx: number;
        dy: number;
        zoom: boolean;
    }) => void;
    onCancel?: () => void;
}
export interface GestureOptions extends GestureHandlers {
    engine?: Engine;
    thresholds?: Partial<IntentThresholds>;
    doubleTapMs?: number;
}
export declare function gestures(el: HTMLElement, opts: GestureOptions): () => void;
