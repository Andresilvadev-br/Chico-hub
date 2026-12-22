/**
 * Accessibility engine. The engine never imposes motion the user asked to reduce:
 * with `reducedMotion: "user"` the platform preference is followed live.
 */
import { REDUCED_MOTION_POLICY } from "../tokens/dna.js";
export class Accessibility {
    options;
    systemReduced = false;
    mql = null;
    listeners = new Set();
    onMql = (e) => {
        this.systemReduced = e.matches;
        this.emit();
    };
    constructor(options = {}) {
        this.options = { reducedMotion: "user", maxIntensity: 1, ...options };
        if (typeof matchMedia === "function") {
            this.mql = matchMedia("(prefers-reduced-motion: reduce)");
            this.systemReduced = this.mql.matches;
            this.mql.addEventListener?.("change", this.onMql);
        }
    }
    get reduced() {
        const s = this.options.reducedMotion;
        return s === "always" || (s === "user" && this.systemReduced);
    }
    get policy() {
        return REDUCED_MOTION_POLICY;
    }
    /** Whether a category of motion is allowed right now. */
    allows(kind) {
        if (!this.reduced)
            return true;
        const p = REDUCED_MOTION_POLICY;
        return kind === "spatial"
            ? p.allowSpatial
            : kind === "parallax"
                ? p.allowParallax
                : kind === "particles"
                    ? p.allowParticles
                    : p.allowScale;
    }
    set(options) {
        const before = this.reduced;
        this.options = { ...this.options, ...options };
        if (before !== this.reduced)
            this.emit();
    }
    /** For tests and hosts without matchMedia (e.g. native webviews bridging the OS flag). */
    setSystemPreference(reduced) {
        this.systemReduced = reduced;
        this.emit();
    }
    onChange(cb) {
        this.listeners.add(cb);
        return () => this.listeners.delete(cb);
    }
    emit() {
        for (const l of this.listeners)
            l(this.reduced);
    }
    destroy() {
        this.mql?.removeEventListener?.("change", this.onMql);
        this.listeners.clear();
    }
}
