/**
 * Ultra Motion Runtime (web). One engine drives every animation of a document through a
 * single on-demand frame loop: no frame is requested while nothing moves.
 */
import { Accessibility } from "../a11y/accessibility.js";
import { PowerMonitor } from "../adaptive/power.js";
import { Telemetry } from "../telemetry/telemetry.js";
import { MotionDNA } from "../tokens/dna.js";
import { createDefaultDriver } from "./driver.js";
import { FidelityController } from "./fidelity.js";
import { RefreshEstimator } from "./refresh.js";
import { FrameScheduler, PRIORITY_ORDER, reportError, } from "./scheduler.js";
let idCounter = 0;
export const nextId = () => ++idCounter;
export class Engine {
    id = nextId();
    driver;
    scheduler = new FrameScheduler();
    telemetry;
    fidelity;
    refresh = new RefreshEstimator();
    a11y;
    power = new PowerMonitor();
    dna;
    options;
    /** Engine time in seconds (sum of applied frame deltas). */
    time = 0;
    /** Global time scale (DevTools slow motion / Studio playback). 1 = real time. */
    timeScale = 1;
    frameCount = 0;
    /** Number of live MotionValues (maintained by MotionValue). */
    valueCount = 0;
    tickables = new Set();
    frameHandle = null;
    lastTimestamp = null;
    suspended = false;
    destroyed = false;
    listeners = new Map();
    frameStart = 0;
    powerPolicy = null;
    inFrame = false;
    constructor(opts = {}) {
        this.driver = opts.driver ?? createDefaultDriver();
        this.options = { maxDelta: 100, budgetFraction: 0.5, compositor: "auto", compositorMaxElements: 32, ...opts };
        this.telemetry = new Telemetry(240, opts.telemetry === "detailed");
        this.fidelity = new FidelityController(opts.fidelity);
        this.a11y = new Accessibility({
            reducedMotion: opts.reducedMotion ?? "user",
            maxIntensity: opts.maxIntensity ?? 1,
        });
        this.dna = opts.profile instanceof MotionDNA ? opts.profile : MotionDNA.profile(opts.profile);
        this.scheduler.onSchedule = () => this.wake();
        this.a11y.onChange((r) => this.emit("reducedmotion", r));
        const browser = typeof document !== "undefined";
        if (opts.powerAware ?? browser) {
            this.power.onChange((p) => this.applyPower(p));
            this.power.start();
        }
        if (opts.devtoolsHook)
            globalThis.__ULTRA_MOTION_X__ = this;
    }
    get reducedMotion() {
        return this.a11y.reduced;
    }
    get fidelitySettings() {
        return this.fidelity.settings;
    }
    get activeCount() {
        return this.tickables.size;
    }
    get isIdle() {
        return this.tickables.size === 0 && this.scheduler.pending === 0;
    }
    setProfile(profile) {
        this.dna = profile instanceof MotionDNA ? profile : MotionDNA.profile(profile);
    }
    setFidelity(level) {
        const c = this.fidelity.setManual(level);
        if (c)
            this.emit("fidelity", c);
    }
    add(t) {
        if (this.destroyed)
            return;
        this.tickables.add(t);
        this.wake();
    }
    remove(t) {
        this.tickables.delete(t);
    }
    has(t) {
        return this.tickables.has(t);
    }
    read(fn, opts) {
        return this.scheduler.schedule("read", fn, opts);
    }
    write(fn, opts) {
        return this.scheduler.schedule("write", fn, opts);
    }
    schedule(phase, fn, opts) {
        return this.scheduler.schedule(phase, fn, opts);
    }
    /** Requests a frame if needed. */
    wake() {
        // Inside a frame, the end-of-frame check decides whether another frame is needed.
        if (this.inFrame || this.frameHandle !== null || this.suspended || this.destroyed)
            return;
        this.frameHandle = this.driver.request(this.onFrame);
    }
    onFrame = (ts) => {
        this.frameHandle = null;
        this.frame(ts);
    };
    /** Remaining budget (ms) in the current frame. */
    budgetLeft() {
        const budget = this.refresh.intervalMs * this.options.budgetFraction;
        return budget - (this.driver.now() - this.frameStart);
    }
    /** Runs one frame at presentation timestamp `ts` (ms). Public for custom drivers. */
    frame(ts) {
        if (this.destroyed)
            return;
        this.inFrame = true;
        try {
            this.runFrame(ts);
        }
        finally {
            this.inFrame = false;
        }
        if (this.tickables.size > 0 || this.scheduler.pending > 0) {
            this.wake();
        }
        else {
            // Idle: stop the loop entirely; the next interval series starts fresh.
            this.lastTimestamp = null;
            this.telemetry.markIdle();
            this.refresh.breakContinuity();
            this.emit("idle", ts);
        }
    }
    runFrame(ts) {
        this.frameStart = this.driver.now();
        const fixed = this.options.fixedStep;
        let dtMs = fixed ?? (this.lastTimestamp === null ? 0 : ts - this.lastTimestamp);
        if (!(dtMs >= 0))
            dtMs = 0;
        dtMs =
            Math.min(dtMs, this.options.maxDelta) *
                (Number.isFinite(this.timeScale) && this.timeScale >= 0 ? this.timeScale : 1);
        this.lastTimestamp = ts;
        if (this.refresh.sample(ts))
            this.telemetry.expectedInterval = this.refresh.intervalMs;
        if (this.refresh.hasEstimate && dtMs > 0) {
            const change = this.fidelity.observe(dtMs > this.refresh.intervalMs * 1.5);
            if (change)
                this.emit("fidelity", change);
        }
        const dt = dtMs / 1000;
        this.time += dt;
        this.frameCount++;
        const remaining = () => this.budgetLeft();
        this.scheduler.run("input", remaining);
        const tUpdate = this.driver.now();
        const ordered = [...this.tickables].sort((a, b) => PRIORITY_ORDER[a.tickPriority] - PRIORITY_ORDER[b.tickPriority]);
        const divisor = this.fidelity.settings.decorativeFrameDivisor;
        const pauseDecorative = this.powerPolicy?.pauseDecorative ?? false;
        for (const t of ordered) {
            if (t.tickPriority === "decorative" || t.tickPriority === "idle") {
                // Decorative work yields to everything else: skipped over budget, throttled by fidelity.
                if (pauseDecorative || divisor === 0 || this.frameCount % divisor !== 0 || remaining() <= 0) {
                    this.telemetry.counters.decorativeSkipped++;
                    continue;
                }
            }
            let keep = false;
            try {
                keep = t.tick(this.time, dt);
            }
            catch (err) {
                reportError(err);
            }
            if (!keep)
                this.tickables.delete(t);
        }
        const updateMs = this.driver.now() - tUpdate;
        this.scheduler.run("update", remaining);
        this.scheduler.run("read", remaining);
        const tWrite = this.driver.now();
        this.scheduler.run("write", remaining);
        const writeMs = this.driver.now() - tWrite;
        this.scheduler.run("post", remaining);
        const work = this.driver.now() - this.frameStart;
        this.telemetry.counters.tasksDeferred = this.scheduler.deferred;
        this.telemetry.counters.tasksDroppedObsolete = this.scheduler.droppedObsolete;
        this.telemetry.record(ts, work, updateMs, writeMs);
        this.emit("frame", ts);
    }
    applyPower(p) {
        this.powerPolicy = p;
        const change = this.fidelity.setCeiling(p.maxFidelity);
        if (change)
            this.emit("fidelity", change);
        if (p.suspend && !this.suspended) {
            this.suspended = true;
            if (this.frameHandle !== null)
                this.driver.cancel(this.frameHandle);
            this.frameHandle = null;
            this.lastTimestamp = null;
            this.refresh.breakContinuity();
            this.telemetry.markIdle();
        }
        else if (!p.suspend && this.suspended) {
            this.suspended = false;
            if (this.tickables.size || this.scheduler.pending)
                this.wake();
        }
        this.emit("power", p);
    }
    on(event, cb) {
        let set = this.listeners.get(event);
        if (!set)
            this.listeners.set(event, (set = new Set()));
        set.add(cb);
        return () => set.delete(cb);
    }
    emit(event, payload) {
        const set = this.listeners.get(event);
        if (!set)
            return;
        for (const l of set) {
            try {
                l(payload);
            }
            catch (err) {
                reportError(err);
            }
        }
    }
    warn(message, detail) {
        this.emit("warning", { message, detail });
    }
    report() {
        return this.telemetry.report({
            refreshHz: this.refresh.hz,
            hasRefreshEstimate: this.refresh.hasEstimate,
            activeAnimations: this.tickables.size,
            activeValues: this.valueCount,
            fidelityLevel: this.fidelity.level,
        });
    }
    /** Stops the loop, detaches observers and drops all work. */
    destroy() {
        this.destroyed = true;
        if (this.frameHandle !== null)
            this.driver.cancel(this.frameHandle);
        this.frameHandle = null;
        this.tickables.clear();
        this.scheduler.clear();
        this.power.stop();
        this.a11y.destroy();
        this.listeners.clear();
        if (globalThis.__ULTRA_MOTION_X__ === this)
            delete globalThis.__ULTRA_MOTION_X__;
        if (defaultEngine === this)
            defaultEngine = null;
    }
}
let defaultEngine = null;
/** The shared engine (created lazily on first use). */
export function getEngine() {
    if (!defaultEngine)
        defaultEngine = new Engine();
    return defaultEngine;
}
/** Replaces the shared engine (e.g. to configure it before any animation starts). */
export function configureEngine(opts) {
    defaultEngine?.destroy();
    defaultEngine = new Engine(opts);
    return defaultEngine;
}
export function createEngine(opts = {}) {
    return new Engine(opts);
}
