/**
 * Semantic Motion Engine: chooses motion by the *function* of an element. Every preset
 * uses the shared Motion DNA, respects reduced motion and never changes colours, fonts,
 * layout rules or behaviour of the host application.
 */
import { type Engine } from "../core/engine.ts";
import { type AnimationControls } from "../dom/animate.ts";
export type SemanticRole = "button" | "card" | "menu" | "tabs" | "modal" | "drawer" | "notification" | "tooltip" | "overlay" | "list" | "navigation" | "disclosure" | "form" | "progress" | "page";
/** Classifies an element (explicit `data-umx` wins over ARIA, ARIA over tag/class heuristics). */
export declare function detectRole(el: Element): SemanticRole | null;
export interface PresetContext {
    engine?: Engine;
}
/** Entrance motion for overlays by role; returns controls (instant under reduced motion). */
export declare function enter(el: Element, role: SemanticRole, ctx?: PresetContext): AnimationControls;
/** Exit motion; resolves when finished. The caller hides/removes the element afterwards. */
export declare function exit(el: Element, role: SemanticRole, ctx?: PresetContext): AnimationControls;
/** Interaction presets (press/hover) — returns a disposer. */
export declare function attachInteraction(el: HTMLElement, role: SemanticRole, ctx?: PresetContext): () => void;
/** Animates a progress indicator's fill to a value in [0, 1] (scaleX on a fill element). */
export declare function progressTo(fill: HTMLElement, value: number, ctx?: PresetContext): AnimationControls;
/** Opens a native `<dialog>` with motion. */
export declare function openDialog(dialog: HTMLDialogElement, modal?: boolean, ctx?: PresetContext): AnimationControls;
/** Closes a native `<dialog>` after its exit motion (focus restoration stays native). */
export declare function closeDialog(dialog: HTMLDialogElement, returnValue?: string, ctx?: PresetContext): Promise<void>;
