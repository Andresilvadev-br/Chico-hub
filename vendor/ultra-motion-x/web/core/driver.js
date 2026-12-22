/** Frame drivers abstract the platform's frame callback so the engine can run in browsers,
 * workers, Node (SSR/tests) and deterministic replays. */
/** requestAnimationFrame-based driver (browsers). Falls back to timers elsewhere. */
export function createDefaultDriver() {
    const g = globalThis;
    const now = () => (typeof performance !== "undefined" ? performance.now() : Date.now());
    if (typeof g.requestAnimationFrame === "function") {
        return {
            kind: "raf",
            now,
            request: (cb) => g.requestAnimationFrame((t) => cb(t)),
            cancel: (h) => cancelAnimationFrame(h),
        };
    }
    return {
        kind: "timer",
        now,
        request: (cb) => setTimeout(() => cb(now()), 16),
        cancel: (h) => clearTimeout(h),
    };
}
/** Deterministic driver: frames only happen when `step()` is called. */
export class ManualDriver {
    kind = "manual";
    time = 0;
    pending = [];
    nextId = 1;
    handles = new Map();
    now() {
        return this.time;
    }
    request(cb) {
        const id = this.nextId++;
        this.handles.set(id, cb);
        this.pending.push(cb);
        return id;
    }
    cancel(h) {
        const cb = this.handles.get(h);
        if (cb)
            this.pending = this.pending.filter((c) => c !== cb);
        this.handles.delete(h);
    }
    get hasPendingFrame() {
        return this.pending.length > 0;
    }
    /** Advances time by `ms` and runs the pending frame callbacks. */
    step(ms = 1000 / 60) {
        this.time += ms;
        const cbs = this.pending;
        this.pending = [];
        this.handles.clear();
        for (const cb of cbs)
            cb(this.time);
    }
    /** Steps until idle or `maxFrames`. Returns frames executed. */
    run(ms = 1000 / 60, maxFrames = 10_000) {
        let n = 0;
        while (this.pending.length && n < maxFrames) {
            this.step(ms);
            n++;
        }
        return n;
    }
}
