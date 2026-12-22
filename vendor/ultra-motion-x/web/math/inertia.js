import { DEFAULT_DECAY, Decay } from "./decay.js";
import { selectSnapPoint } from "./gesture.js";
import { Spring, springParams } from "./spring.js";
export const defaultInertia = () => ({
    decay: { ...DEFAULT_DECAY },
    bounceSpring: springParams({ stiffness: 500, damping: 40 }),
});
/** Piecewise-analytic inertia: decay → boundary spring (rubber band) or snap spring. */
export class Inertia {
    target;
    finishTime;
    phase;
    constructor(p, from, velocity) {
        const min = p.min ?? Number.NEGATIVE_INFINITY;
        const max = p.max ?? Number.POSITIVE_INFINITY;
        if (from < min || from > max) {
            const bound = from < min ? min : max;
            this.phase = { kind: "spring", spring: new Spring(p.bounceSpring, from, bound, velocity) };
            this.target = bound;
        }
        else {
            const decay = new Decay(p.decay, from, velocity);
            if (p.snapPoints?.length) {
                const projected = Math.min(max, Math.max(min, decay.projectedEnd));
                const snap = Math.min(max, Math.max(min, selectSnapPoint(projected, p.snapPoints) ?? projected));
                this.phase = { kind: "spring", spring: new Spring(p.bounceSpring, from, snap, velocity) };
                this.target = snap;
            }
            else {
                const end = decay.projectedEnd;
                const bound = end > max ? max : end < min ? min : null;
                const t = bound === null ? null : decay.timeToReach(bound);
                if (bound !== null && t !== null) {
                    const v = decay.sample(t).velocity;
                    this.phase = {
                        kind: "decayThenSpring",
                        decay,
                        switchTime: t,
                        spring: new Spring(p.bounceSpring, bound, bound, v),
                    };
                    this.target = bound;
                }
                else {
                    this.phase = { kind: "decay", decay };
                    this.target = end;
                }
            }
        }
        const ph = this.phase;
        this.finishTime =
            ph.kind === "spring"
                ? ph.spring.finishTime
                : ph.kind === "decay"
                    ? ph.decay.finishTime
                    : ph.switchTime + ph.spring.finishTime;
    }
    sample(t) {
        const ph = this.phase;
        if (ph.kind === "spring")
            return ph.spring.sample(t);
        if (ph.kind === "decay")
            return ph.decay.sample(t);
        if (t < ph.switchTime)
            return { ...ph.decay.sample(t), done: false };
        return ph.spring.sample(t - ph.switchTime);
    }
}
