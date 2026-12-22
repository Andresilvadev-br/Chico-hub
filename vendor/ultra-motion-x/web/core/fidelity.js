/** Adaptive Fidelity controller (mirror of umx-scheduler::fidelity) with hysteresis. */
export const DEFAULT_FIDELITY = Object.freeze({
    min: 0,
    max: 4,
    initial: 3,
    smoothing: 0.08,
    downgradeThreshold: 0.2,
    upgradeThreshold: 0.02,
    upgradeAfter: 180,
    cooldown: 45,
    locked: false,
});
const SETTINGS = [
    {
        level: 0,
        particles: 0,
        blur: 0,
        effectResolution: 0,
        maxDecorativeLayers: 0,
        decorativeFrameDivisor: 0,
        shadows: false,
        lighting: false,
        shaders: false,
    },
    {
        level: 1,
        particles: 0.25,
        blur: 0.4,
        effectResolution: 0.35,
        maxDecorativeLayers: 2,
        decorativeFrameDivisor: 3,
        shadows: true,
        lighting: false,
        shaders: false,
    },
    {
        level: 2,
        particles: 0.5,
        blur: 0.7,
        effectResolution: 0.5,
        maxDecorativeLayers: 6,
        decorativeFrameDivisor: 2,
        shadows: true,
        lighting: true,
        shaders: true,
    },
    {
        level: 3,
        particles: 0.8,
        blur: 1,
        effectResolution: 0.75,
        maxDecorativeLayers: 12,
        decorativeFrameDivisor: 1,
        shadows: true,
        lighting: true,
        shaders: true,
    },
    {
        level: 4,
        particles: 1,
        blur: 1,
        effectResolution: 1,
        maxDecorativeLayers: 32,
        decorativeFrameDivisor: 1,
        shadows: true,
        lighting: true,
        shaders: true,
    },
];
export const fidelitySettings = (level) => ({ ...SETTINGS[level] });
export class FidelityController {
    config;
    level;
    missRate = 0;
    stable = 0;
    cooldown = 0;
    penalty = 1;
    sinceUpgrade = Number.POSITIVE_INFINITY;
    sinceFailure = 0;
    ceiling = 4;
    history = [];
    constructor(config = {}) {
        this.config = { ...DEFAULT_FIDELITY, ...config };
        this.level = clampLevel(this.config.initial, this.config.min, this.config.max);
    }
    get settings() {
        return fidelitySettings(this.level);
    }
    get effectiveMax() {
        return Math.max(this.config.min, Math.min(this.config.max, this.ceiling));
    }
    setCeiling(c) {
        this.ceiling = c;
        if (this.level > this.effectiveMax)
            return this.change(this.effectiveMax, "ceiling");
        return null;
    }
    setManual(level) {
        if (level === null) {
            this.config.locked = false;
            return null;
        }
        this.config.locked = true;
        return this.change(clampLevel(level, this.config.min, this.effectiveMax), "manual");
    }
    change(to, reason) {
        if (to === this.level)
            return null;
        const c = { from: this.level, to, reason };
        this.level = to;
        this.history.push(c);
        if (this.history.length > 100)
            this.history.shift();
        return c;
    }
    observe(missed) {
        const a = Math.min(1, Math.max(0.001, this.config.smoothing));
        this.missRate = this.missRate * (1 - a) + (missed ? a : 0);
        this.sinceUpgrade++;
        this.sinceFailure++;
        if (this.sinceFailure === this.config.upgradeAfter * 512)
            this.penalty = 1;
        if (this.cooldown > 0) {
            this.cooldown--;
            return null;
        }
        if (this.config.locked)
            return null;
        if (this.missRate > this.config.downgradeThreshold && this.level > this.config.min) {
            this.cooldown = this.config.cooldown;
            this.stable = 0;
            if (this.sinceUpgrade < this.config.upgradeAfter) {
                this.penalty = Math.min(this.penalty * 4, 256);
                this.sinceFailure = 0;
            }
            this.missRate *= 0.5;
            return this.change((this.level - 1), "load");
        }
        if (this.missRate < this.config.upgradeThreshold) {
            this.stable++;
            if (this.stable >= this.config.upgradeAfter * this.penalty && this.level < this.effectiveMax) {
                this.cooldown = this.config.cooldown;
                this.stable = 0;
                this.sinceUpgrade = 0;
                return this.change((this.level + 1), "recovered");
            }
        }
        else {
            this.stable = 0;
        }
        return null;
    }
}
function clampLevel(l, min, max) {
    return Math.round(Math.min(max, Math.max(min, l)));
}
