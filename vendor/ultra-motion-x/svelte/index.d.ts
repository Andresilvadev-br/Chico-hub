/**
 * @ultra-motion-x/svelte — Svelte actions. Actions are plain functions returning
 * `{ update, destroy }`, so no Svelte dependency is needed.
 *
 *   <button use:press>Save</button>
 *   <div use:drag={{ axis: "x", bounds: "parent" }} />
 *   <ul use:layout={items}>{#each items as i (i.id)}<li>{i.name}</li>{/each}</ul>
 */
import { type DragOptions, type SemanticRole } from "@ultra-motion-x/web";
export interface ActionReturn<P> {
    update?: (p: P) => void;
    destroy?: () => void;
}
export declare function press(node: HTMLElement, opts?: {
    scale?: number;
}): ActionReturn<{
    scale?: number;
}>;
export declare function hover(node: HTMLElement, opts?: {
    lift?: number;
    scale?: number;
}): ActionReturn<{
    lift?: number;
    scale?: number;
}>;
export declare function drag(node: HTMLElement, opts?: DragOptions): ActionReturn<DragOptions>;
export declare function enter(node: HTMLElement, role?: SemanticRole): ActionReturn<SemanticRole>;
/** FLIP re-ordered children whenever the parameter (e.g. the list array) changes. */
export declare function layout(node: HTMLElement, _items?: unknown): ActionReturn<unknown>;
export declare function tilt(node: HTMLElement, opts?: {
    max?: number;
}): ActionReturn<{
    max?: number;
}>;
