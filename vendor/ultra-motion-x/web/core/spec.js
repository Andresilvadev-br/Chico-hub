/** Converts user-facing transition options (milliseconds, tokens) into AnimationSpecs. */
import { DEFAULT_DECAY } from "../math/decay.js";
import { resolveEasing } from "../math/easing.js";
import { defaultInertia } from "../math/inertia.js";
import { MotionError, springParams } from "../math/spring.js";
const SPRING_KEYS = [
    "stiffness",
    "damping",
    "mass",
    "response",
    "dampingRatio",
    "bounce",
    "restDelta",
    "restSpeed",
];
export function resolveSpring(opts, dna) {
    if (typeof opts.spring === "string")
        return { ...dna.spring(opts.spring), clampOvershoot: opts.clamp ?? false };
    const explicit = { ...(opts.spring ?? {}) };
    for (const k of SPRING_KEYS)
        if (opts[k] !== undefined)
            explicit[k] = opts[k];
    const hasPhysical = SPRING_KEYS.some((k) => explicit[k] !== undefined);
    if (!hasPhysical && opts.duration === undefined)
        return { ...dna.spring("standard"), clampOvershoot: opts.clamp ?? false };
    return springParams({
        ...explicit,
        ...(opts.duration !== undefined && explicit.stiffness === undefined && explicit.response === undefined
            ? { duration: opts.duration }
            : {}),
        clampOvershoot: opts.clamp ?? false,
    });
}
/** Resolves a transition for a single scalar. `keyframeCount > 1` selects keyframes. */
export function resolveSpec(opts, dna, keyframeValues) {
    const delay = (opts.delay ?? 0) / 1000;
    if (delay < 0 || !Number.isFinite(delay))
        throw new MotionError("E_RANGE", "delay must be ≥ 0");
    let type = opts.type;
    if (!type) {
        if (keyframeValues && keyframeValues.length > 2)
            type = "keyframes";
        else if (opts.ease !== undefined ||
            (opts.duration !== undefined && opts.bounce === undefined && opts.spring === undefined))
            type = "tween";
        else
            type = "spring";
    }
    switch (type) {
        case "instant":
            return { type: "instant" };
        case "tween": {
            const easing = resolveEasing(Array.isArray(opts.ease) && typeof opts.ease[0] !== "number"
                ? opts.ease[0]
                : opts.ease, dna.easing("standard"));
            return { type: "tween", duration: (opts.duration ?? dna.duration("normal")) / 1000, easing, delay };
        }
        case "spring":
            return { type: "spring", spring: resolveSpring(opts, dna), delay };
        case "keyframes": {
            if (!keyframeValues || keyframeValues.length < 1)
                throw new MotionError("E_KEYFRAMES", "keyframes need values");
            const eases = Array.isArray(opts.ease) && typeof opts.ease[0] !== "number"
                ? opts.ease
                : opts.ease
                    ? [opts.ease]
                    : [];
            return {
                type: "keyframes",
                keyframes: { values: keyframeValues, offsets: opts.times, easings: eases.map((e) => resolveEasing(e)) },
                duration: (opts.duration ?? dna.duration("slow")) / 1000,
                delay,
            };
        }
        case "decay": {
            const decay = {
                ...DEFAULT_DECAY,
                timeConstant: opts.timeConstant !== undefined ? opts.timeConstant / 1000 : dna.data.flingTimeConstant,
            };
            return { type: "decay", decay };
        }
        case "inertia": {
            const base = defaultInertia();
            return {
                type: "inertia",
                inertia: {
                    decay: {
                        ...base.decay,
                        timeConstant: opts.timeConstant !== undefined ? opts.timeConstant / 1000 : dna.data.flingTimeConstant,
                    },
                    bounceSpring: springParams({ stiffness: opts.bounceStiffness ?? 500, damping: opts.bounceDamping ?? 40 }),
                    min: opts.min,
                    max: opts.max,
                    snapPoints: opts.snapTo,
                },
            };
        }
        default:
            throw new MotionError("E_SPEC_TYPE", `unknown transition type \`${String(type)}\``);
    }
}
