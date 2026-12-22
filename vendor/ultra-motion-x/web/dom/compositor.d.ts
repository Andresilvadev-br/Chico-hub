/**
 * Compositor path: hands an animation to the Web Animations API so the browser compositor
 * keeps it smooth even if the main thread is busy. The MotionValues keep sampling the same
 * analytic generators, so an interruption can hand control back to the frame loop with the
 * exact current position and velocity. Only compositor-friendly properties are eligible:
 * `opacity` (auto) and full transform groups (explicit opt-in).
 */
import type { ValueAnimation } from "../core/motion-value.ts";
import type { ElementTarget } from "./element-target.ts";
export declare class CompositorRun {
    readonly target: ElementTarget;
    readonly props: string[];
    readonly waapi: Animation;
    private done;
    constructor(target: ElementTarget, props: string[], waapi: Animation);
    /** Returns control to the frame loop (interruption or completion). */
    release(): void;
}
export declare function activeCompositorRun(t: ElementTarget): CompositorRun | undefined;
/** Bakes generators into WAAPI keyframes; returns null when not eligible. */
export declare function startCompositor(target: ElementTarget, entries: Array<{
    prop: string;
    unit: string;
    anim: ValueAnimation;
}>, kind: "opacity" | "transform"): CompositorRun | null;
