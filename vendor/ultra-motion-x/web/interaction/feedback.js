/**
 * Immediate interaction feedback: press, hover, focus and magnetic attraction.
 * Feedback starts on `pointerdown` (not `click`) so the response is visible on the very
 * next frame. Nothing here calls `preventDefault`: native behaviour is preserved.
 */
import { getEngine } from "../core/engine.js";
import { resolveSpec } from "../core/spec.js";
import { ElementTarget } from "../dom/element-target.js";
import { magneticOffset2D } from "../math/gesture.js";
const isDisabled = (el) => el.hasAttribute("disabled") || el.getAttribute("aria-disabled") === "true";
export function press(el, opts = {}) {
    const engine = opts.engine ?? getEngine();
    const t = ElementTarget.for(el, engine);
    let down = false;
    const pressScale = () => (engine.a11y.allows("scale") ? (opts.scale ?? engine.dna.data.pressScale) : 1);
    const begin = (ts) => {
        if (isDisabled(el))
            return;
        engine.telemetry.noteInput(ts);
        down = true;
        t.value("scale").animate(pressScale(), resolveSpec({ spring: "snappy" }, engine.dna), { priority: "interaction" });
        if (opts.y)
            t.value("y", "px").animate(opts.y, resolveSpec({ spring: "snappy" }, engine.dna), { priority: "interaction" });
        opts.onPress?.();
    };
    const end = (cancelled) => {
        if (!down)
            return;
        down = false;
        t.value("scale").animate(1, resolveSpec({ spring: "bouncy" }, engine.dna), { priority: "interaction" });
        if (opts.y)
            t.value("y", "px").animate(0, resolveSpec({ spring: "bouncy" }, engine.dna), { priority: "interaction" });
        opts.onRelease?.(cancelled);
    };
    const onDown = (e) => {
        if (e.pointerType === "mouse" && e.button !== 0)
            return;
        begin(e.timeStamp);
    };
    const onUp = () => end(false);
    const onCancel = () => end(true);
    const onKeyDown = (e) => {
        if ((e.key === "Enter" || e.key === " ") && !e.repeat && e.target === el)
            begin(e.timeStamp);
    };
    const onKeyUp = (e) => {
        if (e.key === "Enter" || e.key === " ")
            end(false);
    };
    el.addEventListener("pointerdown", onDown);
    el.addEventListener("pointerup", onUp);
    el.addEventListener("pointerleave", onCancel);
    el.addEventListener("pointercancel", onCancel);
    el.addEventListener("keydown", onKeyDown);
    el.addEventListener("keyup", onKeyUp);
    el.addEventListener("blur", onCancel);
    return () => {
        el.removeEventListener("pointerdown", onDown);
        el.removeEventListener("pointerup", onUp);
        el.removeEventListener("pointerleave", onCancel);
        el.removeEventListener("pointercancel", onCancel);
        el.removeEventListener("keydown", onKeyDown);
        el.removeEventListener("keyup", onKeyUp);
        el.removeEventListener("blur", onCancel);
    };
}
/** Hover lift for fine pointers only (touch devices never get stuck hover states). */
export function hover(el, opts = {}) {
    const engine = opts.engine ?? getEngine();
    const t = ElementTarget.for(el, engine);
    const enter = (e) => {
        if (e.pointerType !== "mouse" && e.pointerType !== "pen")
            return;
        const lift = engine.a11y.allows("spatial") ? (opts.lift ?? engine.dna.data.hoverLift) : 0;
        t.value("y", "px").animate(-lift, resolveSpec({ spring: "gentle" }, engine.dna), { priority: "normal" });
        if (opts.scale && engine.a11y.allows("scale"))
            t.value("scale").animate(opts.scale, resolveSpec({ spring: "gentle" }, engine.dna));
    };
    const leave = () => {
        t.value("y", "px").animate(0, resolveSpec({ spring: "gentle" }, engine.dna), { priority: "normal" });
        if (opts.scale)
            t.value("scale").animate(1, resolveSpec({ spring: "gentle" }, engine.dna));
    };
    el.addEventListener("pointerenter", enter);
    el.addEventListener("pointerleave", leave);
    return () => {
        el.removeEventListener("pointerenter", enter);
        el.removeEventListener("pointerleave", leave);
    };
}
/** Magnetic attraction toward the pointer (decorative; disabled under reduced motion). */
export function magnetic(el, opts = {}) {
    const engine = opts.engine ?? getEngine();
    const t = ElementTarget.for(el, engine);
    const radius = opts.radius ?? 80;
    const strength = opts.strength ?? 0.3;
    const spec = () => resolveSpec({ spring: "gentle" }, engine.dna);
    let rect = null;
    const move = (e) => {
        if (!engine.a11y.allows("spatial") || e.pointerType === "touch")
            return;
        if (!rect)
            rect = el.getBoundingClientRect();
        const cx = rect.left + rect.width / 2 - t.value("x", "px").get();
        const cy = rect.top + rect.height / 2 - t.value("y", "px").get();
        const [dx, dy] = magneticOffset2D(e.clientX - cx, e.clientY - cy, radius + Math.max(rect.width, rect.height) / 2, strength);
        t.value("x", "px").animate(dx, spec(), { priority: "decorative" });
        t.value("y", "px").animate(dy, spec(), { priority: "decorative" });
    };
    const leave = () => {
        rect = null;
        t.value("x", "px").animate(0, spec(), { priority: "decorative" });
        t.value("y", "px").animate(0, spec(), { priority: "decorative" });
    };
    const area = el.parentElement ?? el;
    area.addEventListener("pointermove", move, { passive: true });
    area.addEventListener("pointerleave", leave);
    const invalidate = () => {
        rect = null;
    };
    addEventListener("scroll", invalidate, { passive: true, capture: true });
    addEventListener("resize", invalidate, { passive: true });
    return () => {
        area.removeEventListener("pointermove", move);
        area.removeEventListener("pointerleave", leave);
        removeEventListener("scroll", invalidate, { capture: true });
        removeEventListener("resize", invalidate);
    };
}
