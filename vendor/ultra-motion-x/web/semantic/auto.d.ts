/**
 * Automatic Motion Discovery at runtime: finds eligible elements, attaches semantic presets
 * and keeps working as the DOM changes. Framework-agnostic: it only observes the DOM.
 *
 * Opt out per subtree with `data-umx="off"`; force a role with `data-umx="card"` etc.
 * Elements whose CSS already transitions `transform`/`opacity` are left alone (conflict
 * avoidance) and reported through `engine.warn`.
 */
import { type Engine } from "../core/engine.ts";
import { type SemanticRole } from "./semantic.ts";
export interface AutoEnhanceOptions {
    engine?: Engine;
    root?: ParentNode & Node;
    /** Roles to enhance (default: all supported). */
    roles?: SemanticRole[];
    /** Animate list re-orders/insertions (FLIP) in `[data-umx="list"]` / `[role=list]`. */
    lists?: boolean;
}
export interface AutoEnhanceController {
    refresh(): void;
    destroy(): void;
    stats(): Record<string, number>;
}
export declare function autoEnhance(opts?: AutoEnhanceOptions): AutoEnhanceController;
