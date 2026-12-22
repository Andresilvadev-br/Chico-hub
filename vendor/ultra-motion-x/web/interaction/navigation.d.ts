/**
 * Focus navigation helpers (roving tabindex) and a gamepad bridge that maps D-pad / stick
 * input to focus movement. Native keyboard behaviour and screen readers are untouched:
 * these helpers only move focus between focusable elements.
 */
export interface RovingOptions {
    orientation?: "horizontal" | "vertical" | "grid";
    columns?: number;
    loop?: boolean;
    selector?: string;
}
export declare function rovingFocus(container: HTMLElement, opts?: RovingOptions): () => void;
export interface GamepadOptions {
    /** Container whose focusable children are navigated. */
    root?: HTMLElement;
    deadzone?: number;
    repeatMs?: number;
}
/**
 * Polls connected gamepads only while one is connected (no idle polling) and moves focus
 * spatially toward the pressed direction; button 0 (A / Cross) clicks the focused element.
 */
export declare function gamepadNavigation(opts?: GamepadOptions): () => void;
