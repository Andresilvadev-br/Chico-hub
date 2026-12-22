/**
 * Official motion preset library. Every preset is built from the same core and the shared
 * Motion DNA, is light by default (no infinite decorative loops unless asked) and returns a
 * disposer or controls so it can be removed cleanly.
 */
import { getEngine } from "../core/engine.js";
import { MotionValue } from "../core/motion-value.js";
import { resolveSpec } from "../core/spec.js";
import { animate } from "../dom/animate.js";
import { ElementTarget } from "../dom/element-target.js";
import { drag } from "../interaction/drag.js";
import { hover, magnetic, press } from "../interaction/feedback.js";
import { layoutTransition } from "../living/layout.js";
import { viewTransition } from "../living/shared.js";
import { tilt } from "../living/spatial.js";
import { closeDialog, enter, exit, openDialog, progressTo } from "../semantic/semantic.js";
const eng = (c) => c?.engine ?? getEngine();
/** Animated tab indicator: moves/resizes `indicator` under `tab` (FLIP on x and width). */
export function tabIndicator(indicator, tab, ctx) {
    const engine = eng(ctx);
    const parent = indicator.offsetParent;
    const base = parent?.getBoundingClientRect().left ?? 0;
    const r = tab.getBoundingClientRect();
    indicator.style.transformOrigin = "0 0";
    const width = indicator.offsetWidth || 1;
    return animate(indicator, { x: r.left - base, scaleX: r.width / width }, { engine, spring: "snappy" });
}
/** Expands/collapses an element's height (measures content; ends on `height: auto`). */
export async function expand(el, open, ctx) {
    const engine = eng(ctx);
    const from = el.getBoundingClientRect().height;
    el.style.overflow = "hidden";
    const to = open ? el.scrollHeight : 0;
    el.style.height = `${from}px`;
    const t = ElementTarget.for(el, engine);
    const h = t.value("height", "px");
    h.set(from);
    await h.animate(to, resolveSpec({ spring: "standard", clamp: true }, engine.dna)).finished;
    if (open) {
        el.style.height = "";
        el.style.overflow = "";
    }
}
/** Smooth programmatic scrolling with a spring (instant under reduced motion). */
export function scrollToY(y, ctx) {
    const engine = eng(ctx);
    const c = ctx?.container;
    const current = c ? c.scrollTop : scrollY;
    if (engine.reducedMotion) {
        c ? (c.scrollTop = y) : scrollTo(0, y);
        return Promise.resolve();
    }
    const mv = new MotionValue(current, engine, { name: "scroll" });
    const off = mv.on("change", (v) => engine.write(() => (c ? (c.scrollTop = v) : scrollTo(0, v)), { key: "umx:scroll" }));
    // Any user scroll input cancels the programmatic scroll immediately.
    const cancel = () => mv.stop();
    const target = c ?? globalThis;
    target.addEventListener("wheel", cancel, { passive: true, once: true });
    target.addEventListener("touchstart", cancel, { passive: true, once: true });
    return mv
        .animate(y, resolveSpec({ spring: "gentle", clamp: true }, engine.dna), { priority: "interaction" })
        .finished.then((o) => {
        off();
        mv.destroy();
        target.removeEventListener("wheel", cancel);
        target.removeEventListener("touchstart", cancel);
        return o;
    });
}
/** Skeleton/loading shimmer: decorative, paused while offscreen, stopped by the disposer. */
export function loadingPulse(el, ctx) {
    const engine = eng(ctx);
    let controls = null;
    const start = () => {
        if (controls || engine.reducedMotion)
            return;
        controls = animate(el, { opacity: [1, 0.55, 1] }, {
            engine,
            duration: 1400,
            ease: "easeInOut",
            repeat: Number.POSITIVE_INFINITY,
            priority: "decorative",
            compositor: true,
        });
    };
    const stop = () => {
        controls?.cancel();
        controls = null;
        ElementTarget.peek(el)?.value("opacity").set(1);
    };
    const io = typeof IntersectionObserver !== "undefined"
        ? new IntersectionObserver((e) => (e[0]?.isIntersecting ? start() : stop()))
        : null;
    io ? io.observe(el) : start();
    return () => {
        io?.disconnect();
        stop();
    };
}
/** Window/panel opening from a source element (shared-element style), e.g. desktop apps. */
export function openWindow(win, origin, ctx) {
    const engine = eng(ctx);
    if (origin && !engine.reducedMotion) {
        const a = origin.getBoundingClientRect();
        const b = win.getBoundingClientRect();
        win.style.transformOrigin = `${a.left + a.width / 2 - b.left}px ${a.top + a.height / 2 - b.top}px`;
    }
    return animate(win, engine.reducedMotion ? { opacity: [0, 1] } : { opacity: [0, 1], scale: [0.9, 1] }, {
        engine,
        spring: "standard",
        transitions: { opacity: { duration: engine.dna.duration("fast") } },
    });
}
export const presets = {
    button: (el, ctx) => press(el, { engine: eng(ctx) }),
    card: (el, ctx) => {
        const a = hover(el, { engine: eng(ctx) });
        const b = press(el, { engine: eng(ctx), scale: 0.985 });
        return () => {
            a();
            b();
        };
    },
    menu: {
        enter: (el, ctx) => enter(el, "menu", ctx),
        exit: (el, ctx) => exit(el, "menu", ctx),
    },
    modal: {
        open: openDialog,
        close: closeDialog,
        enter: (el, ctx) => enter(el, "modal", ctx),
        exit: (el, ctx) => exit(el, "modal", ctx),
    },
    drawer: {
        enter: (el, ctx) => enter(el, "drawer", ctx),
        exit: (el, ctx) => exit(el, "drawer", ctx),
    },
    notification: {
        enter: (el, ctx) => enter(el, "notification", ctx),
        exit: (el, ctx) => exit(el, "notification", ctx),
    },
    tooltip: {
        enter: (el, ctx) => enter(el, "tooltip", ctx),
        exit: (el, ctx) => exit(el, "tooltip", ctx),
    },
    overlay: {
        enter: (el, ctx) => animate(el, { opacity: [0, 1] }, { engine: eng(ctx), duration: eng(ctx).dna.duration("fast") }),
        exit: (el, ctx) => animate(el, { opacity: 0 }, { engine: eng(ctx), duration: eng(ctx).dna.duration("fast") }),
    },
    list: (container, mutate, ctx) => layoutTransition(container, mutate, { engine: eng(ctx), mode: "position", stagger: eng(ctx).dna.data.stagger / 4 }),
    tabs: tabIndicator,
    page: (update, ctx) => viewTransition(update, { engine: eng(ctx) }),
    window: openWindow,
    draggable: (el, opts) => drag(el, opts),
    scroll: scrollToY,
    loading: loadingPulse,
    progress: progressTo,
    expand,
    magnetic: (el, ctx) => magnetic(el, { ...ctx, engine: eng(ctx) }),
    spatial: (el, ctx) => tilt(el, { ...ctx, engine: eng(ctx) }),
    /** Forms: intentionally no decorative motion; only a focus ring transition via CSS tokens. */
    form: (form) => {
        form.style.setProperty("--umx-focus-transition", "box-shadow var(--umx-duration-fast, 120ms) ease-out");
        return () => form.style.removeProperty("--umx-focus-transition");
    },
};
