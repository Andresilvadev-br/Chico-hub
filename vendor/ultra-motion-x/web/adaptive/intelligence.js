import { percentile } from "../core/stats.js";
import { MotionDNA } from "../tokens/dna.js";
/** Users interacting rapidly get shorter motion (never longer than the profile). */
export class TempoModule {
    name = "tempo";
    times = [];
    observe(s) {
        if (s.kind !== "press" && s.kind !== "key")
            return;
        this.times.push(s.time);
        if (this.times.length > 20)
            this.times.shift();
    }
    suggest() {
        if (this.times.length < 5)
            return null;
        const gaps = this.times.slice(1).map((t, i) => t - this.times[i]);
        const median = percentile(gaps, 0.5);
        // ≤ 250 ms between actions → 0.65×; ≥ 900 ms → 1×; linear in between.
        const f = 0.65 + (0.35 * Math.min(1, Math.max(0, median - 250))) / 650;
        return { speed: Math.round(f * 100) / 100 };
    }
}
/** Frequent gesture cancellations suggest the motion feels too aggressive: soften springs. */
export class CancellationModule {
    name = "cancellations";
    recent = [];
    observe(s) {
        if (s.kind !== "drag" && s.kind !== "cancel")
            return;
        this.recent.push(s.kind === "cancel" ? 1 : 0);
        if (this.recent.length > 20)
            this.recent.shift();
    }
    suggest() {
        if (this.recent.length < 6)
            return null;
        const rate = this.recent.reduce((a, b) => a + b, 0) / this.recent.length;
        return rate > 0.3 ? { softness: Math.min(0.15, rate - 0.3) } : null;
    }
}
export class MotionIntelligence {
    engine;
    modules;
    base;
    applied = { speed: 1, softness: 0 };
    threshold;
    disposers = [];
    constructor(engine, opts = {}) {
        this.engine = engine;
        this.base = engine.dna;
        this.modules = opts.modules ?? [new TempoModule(), new CancellationModule()];
        this.threshold = opts.threshold ?? 0.08;
    }
    /** Listens to document input (no data leaves the page). */
    attach(target = globalThis) {
        const on = (type, kind) => {
            const fn = (e) => this.observe({ kind, time: e.timeStamp });
            target.addEventListener(type, fn, { passive: true, capture: true });
            this.disposers.push(() => target.removeEventListener(type, fn, { capture: true }));
        };
        on("pointerdown", "press");
        on("keydown", "key");
        on("pointercancel", "cancel");
        return this;
    }
    observe(sample) {
        for (const m of this.modules)
            m.observe(sample);
        this.update();
    }
    get adjustment() {
        return { ...this.applied };
    }
    /** Recomputes the adapted profile; applied only when the engine is idle. */
    update() {
        let speed = 1;
        let softness = 0;
        for (const m of this.modules) {
            const s = m.suggest();
            if (s?.speed !== undefined)
                speed = Math.min(speed, s.speed);
            if (s?.softness !== undefined)
                softness = Math.max(softness, s.softness);
        }
        const delta = Math.abs(speed - this.applied.speed) + Math.abs(softness - this.applied.softness);
        if (delta < this.threshold)
            return;
        const apply = () => {
            this.applied = { speed, softness };
            this.engine.setProfile(adaptProfile(this.base, speed, softness));
        };
        if (this.engine.isIdle)
            apply();
        else {
            const off = this.engine.on("idle", () => {
                off();
                apply();
            });
        }
    }
    /** Restores the original profile and stops observing. */
    detach() {
        for (const d of this.disposers)
            d();
        this.disposers = [];
        this.engine.setProfile(this.base);
    }
}
/** Derives a profile: durations and spring responses × speed; damping ratios + softness. */
export function adaptProfile(base, speed, softness = 0) {
    const s = Math.min(1, Math.max(0.5, speed));
    const d = base.data;
    const scaleSpring = (t) => ({
        response: t.response * s,
        dampingRatio: Math.min(1.2, t.dampingRatio + softness),
    });
    const data = {
        ...d,
        duration: {
            instant: d.duration.instant,
            fast: d.duration.fast * s,
            normal: d.duration.normal * s,
            slow: d.duration.slow * s,
            page: d.duration.page * s,
        },
        spring: {
            snappy: scaleSpring(d.spring.snappy),
            standard: scaleSpring(d.spring.standard),
            gentle: scaleSpring(d.spring.gentle),
            bouncy: scaleSpring(d.spring.bouncy),
        },
    };
    return new MotionDNA(`${base.name}+adaptive`, data);
}
