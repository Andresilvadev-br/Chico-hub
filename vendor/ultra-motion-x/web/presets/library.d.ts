/**
 * Official motion preset library. Every preset is built from the same core and the shared
 * Motion DNA, is light by default (no infinite decorative loops unless asked) and returns a
 * disposer or controls so it can be removed cleanly.
 */
import { type Engine } from "../core/engine.ts";
import { type AnimationControls } from "../dom/animate.ts";
import { type DragOptions } from "../interaction/drag.ts";
import { closeDialog, openDialog, progressTo } from "../semantic/semantic.ts";
type Ctx = {
    engine?: Engine;
};
/** Animated tab indicator: moves/resizes `indicator` under `tab` (FLIP on x and width). */
export declare function tabIndicator(indicator: HTMLElement, tab: HTMLElement, ctx?: Ctx): AnimationControls;
/** Expands/collapses an element's height (measures content; ends on `height: auto`). */
export declare function expand(el: HTMLElement, open: boolean, ctx?: Ctx): Promise<void>;
/** Smooth programmatic scrolling with a spring (instant under reduced motion). */
export declare function scrollToY(y: number, ctx?: Ctx & {
    container?: HTMLElement;
}): Promise<unknown>;
/** Skeleton/loading shimmer: decorative, paused while offscreen, stopped by the disposer. */
export declare function loadingPulse(el: HTMLElement, ctx?: Ctx): () => void;
/** Window/panel opening from a source element (shared-element style), e.g. desktop apps. */
export declare function openWindow(win: HTMLElement, origin?: Element, ctx?: Ctx): AnimationControls;
export declare const presets: {
    readonly button: (el: HTMLElement, ctx?: Ctx) => () => void;
    readonly card: (el: HTMLElement, ctx?: Ctx) => () => void;
    readonly menu: {
        readonly enter: (el: Element, ctx?: Ctx) => AnimationControls;
        readonly exit: (el: Element, ctx?: Ctx) => AnimationControls;
    };
    readonly modal: {
        readonly open: typeof openDialog;
        readonly close: typeof closeDialog;
        readonly enter: (el: Element, ctx?: Ctx) => AnimationControls;
        readonly exit: (el: Element, ctx?: Ctx) => AnimationControls;
    };
    readonly drawer: {
        readonly enter: (el: Element, ctx?: Ctx) => AnimationControls;
        readonly exit: (el: Element, ctx?: Ctx) => AnimationControls;
    };
    readonly notification: {
        readonly enter: (el: Element, ctx?: Ctx) => AnimationControls;
        readonly exit: (el: Element, ctx?: Ctx) => AnimationControls;
    };
    readonly tooltip: {
        readonly enter: (el: Element, ctx?: Ctx) => AnimationControls;
        readonly exit: (el: Element, ctx?: Ctx) => AnimationControls;
    };
    readonly overlay: {
        readonly enter: (el: Element, ctx?: Ctx) => AnimationControls;
        readonly exit: (el: Element, ctx?: Ctx) => AnimationControls;
    };
    readonly list: (container: Element, mutate: () => void | Promise<void>, ctx?: Ctx) => Promise<void>;
    readonly tabs: typeof tabIndicator;
    readonly page: (update: () => void | Promise<void>, ctx?: Ctx) => Promise<void>;
    readonly window: typeof openWindow;
    readonly draggable: (el: HTMLElement, opts?: DragOptions) => import("../interaction/drag.ts").DragController;
    readonly scroll: typeof scrollToY;
    readonly loading: typeof loadingPulse;
    readonly progress: typeof progressTo;
    readonly expand: typeof expand;
    readonly magnetic: (el: HTMLElement, ctx?: Ctx & {
        radius?: number;
        strength?: number;
    }) => () => void;
    readonly spatial: (el: HTMLElement, ctx?: Ctx & {
        max?: number;
    }) => () => void;
    /** Forms: intentionally no decorative motion; only a focus ring transition via CSS tokens. */
    readonly form: (form: HTMLElement) => () => string;
};
export {};
