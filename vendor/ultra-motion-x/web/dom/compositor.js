import { composeTransform } from "./props.js";
const SAMPLES_PER_SECOND = 60;
const MAX_SAMPLES = 90;
const active = new WeakMap();
export class CompositorRun {
    target;
    props;
    waapi;
    done = false;
    constructor(target, props, waapi) {
        this.target = target;
        this.props = props;
        this.waapi = waapi;
    }
    /** Returns control to the frame loop (interruption or completion). */
    release() {
        if (this.done)
            return;
        this.done = true;
        for (const p of this.props)
            this.target.setDelegated(p, false);
        this.target.setDelegated("transform", false);
        this.target.flush();
        try {
            this.waapi.cancel();
        }
        catch {
            /* already finished */
        }
        if (active.get(this.target) === this)
            active.delete(this.target);
    }
}
export function activeCompositorRun(t) {
    return active.get(t);
}
/** Bakes generators into WAAPI keyframes; returns null when not eligible. */
export function startCompositor(target, entries, kind) {
    const el = target.el;
    if (typeof el.animate !== "function")
        return null;
    const gens = entries.map((e) => e.anim.gen);
    if (gens.some((g) => !Number.isFinite(g.duration) || g.duration <= 0))
        return null;
    const duration = Math.max(...gens.map((g) => g.duration));
    // Linear interpolation between samples; the cap bounds the cost of long animations.
    const n = Math.min(MAX_SAMPLES, Math.max(2, Math.ceil(duration * SAMPLES_PER_SECOND)));
    const frames = new Array(n + 1);
    // Static (non-animated) transform components keep their current value and unit.
    const map = kind === "transform" ? target.numericSnapshot() : null;
    const animated = entries.map((e) => ({ slot: { value: 0, unit: e.unit }, prop: e.prop }));
    if (map)
        for (const a of animated)
            map.set(a.prop, a.slot);
    for (let i = 0; i <= n; i++) {
        const t = (duration * i) / n;
        if (kind === "opacity") {
            frames[i] = { opacity: String(clamp01(gens[0].sample(t).value)) };
        }
        else {
            for (let k = 0; k < animated.length; k++)
                animated[k].slot.value = gens[k].sample(t).value;
            frames[i] = { transform: composeTransform((p) => map.get(p)) || "none" };
        }
    }
    previous(target)?.release();
    const waapi = el.animate(frames, { duration: duration * 1000, easing: "linear", fill: "forwards" });
    const run = new CompositorRun(target, entries.map((e) => e.prop), waapi);
    for (const e of entries)
        target.setDelegated(e.prop, true);
    if (kind === "transform")
        target.setDelegated("transform", true);
    active.set(target, run);
    let remaining = entries.length;
    for (const e of entries) {
        e.anim.finished.then(() => {
            remaining--;
            if (remaining === 0 || e.anim.state !== "completed")
                run.release();
        });
    }
    return run;
}
function previous(t) {
    return active.get(t);
}
const clamp01 = (v) => Math.min(1, Math.max(0, v));
