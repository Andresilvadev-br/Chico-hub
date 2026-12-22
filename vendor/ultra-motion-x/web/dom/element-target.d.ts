/**
 * ElementTarget: binds MotionValues to one DOM element and renders them with batched,
 * minimal style writes (partial updates: only properties whose serialized value changed
 * are written). Transforms and filters are composed in a fixed order. Existing CSS
 * transforms present before Ultra Motion X touched the element are preserved.
 */
import type { Engine } from "../core/engine.ts";
import { MotionValue } from "../core/motion-value.ts";
import { type Rgba } from "../math/color.ts";
import { type NumericValue } from "./props.ts";
export declare class ElementTarget {
    readonly el: HTMLElement | SVGElement;
    readonly engine: Engine;
    private slots;
    private written;
    private dirty;
    private baseTransform;
    private baseFilter;
    private willChange;
    private authorWillChange;
    private releaseTimer;
    private unsubs;
    private delegated;
    private readonly writeKey;
    private static seq;
    static for(el: Element, engine: Engine): ElementTarget;
    static peek(el: Element): ElementTarget | undefined;
    private constructor();
    /** Current numeric value of a property (reads the DOM on first access). */
    read(prop: string): NumericValue;
    readColor(prop: string): Rgba | null;
    /** Returns (creating if needed) the MotionValue for a numeric property. */
    value(prop: string, unit?: string): MotionValue;
    /** Prepares a colour transition and returns its progress value (0 → 1). */
    colorValue(prop: string, to: Rgba): MotionValue;
    private watch;
    /** Marks the element dirty; one write per element per frame. */
    invalidate(): void;
    setDelegated(prop: string, on: boolean): void;
    /** Writes the composed styles. Normally called from the engine's write phase. */
    flush(): void;
    private numeric;
    private put;
    /** Transient compositor promotion while animating transforms/opacity. */
    private promote;
    private scheduleRelease;
    get animating(): boolean;
    /** Current numeric values with their units (colour slots excluded). */
    numericSnapshot(): Map<string, NumericValue>;
    values(): Map<string, MotionValue>;
    stop(): void;
    /** Detaches from the element (unmount). Leaves the last written styles in place. */
    destroy(): void;
}
/** Number of elements currently promoted with will-change (for telemetry). */
export declare function promotedCount(): number;
