/**
 * @ultra-motion-x/svelte — Svelte actions. Actions are plain functions returning
 * `{ update, destroy }`, so no Svelte dependency is needed.
 *
 *   <button use:press>Save</button>
 *   <div use:drag={{ axis: "x", bounds: "parent" }} />
 *   <ul use:layout={items}>{#each items as i (i.id)}<li>{i.name}</li>{/each}</ul>
 */
import { drag as dragImpl, enter as enterImpl, hover as hoverImpl, LayoutTracker, press as pressImpl, tilt as tiltImpl, } from "@ultra-motion-x/web";
export function press(node, opts = {}) {
    let off = pressImpl(node, opts);
    return {
        update(p) {
            off();
            off = pressImpl(node, p);
        },
        destroy: () => off(),
    };
}
export function hover(node, opts = {}) {
    let off = hoverImpl(node, opts);
    return {
        update(p) {
            off();
            off = hoverImpl(node, p);
        },
        destroy: () => off(),
    };
}
export function drag(node, opts = {}) {
    let c = dragImpl(node, opts);
    return {
        update(p) {
            c.destroy();
            c = dragImpl(node, p);
        },
        destroy: () => c.destroy(),
    };
}
export function enter(node, role = "page") {
    enterImpl(node, role);
    return {};
}
/** FLIP re-ordered children whenever the parameter (e.g. the list array) changes. */
export function layout(node, _items) {
    const t = new LayoutTracker(node);
    return {
        update() {
            // Svelte calls update after the DOM changed.
            t.measure();
        },
    };
}
export function tilt(node, opts = {}) {
    const off = tiltImpl(node, opts);
    return { destroy: off };
}
