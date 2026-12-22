/**
 * Universal Motion Graph (web runtime). Same semantics as `umx-graph` (Rust): states,
 * transitions with guards and interruption policies, relations evaluated in topological
 * order, gesture hand-off and live mutation that only retargets properties whose goal
 * changed. Accepts graph definitions produced by the MDL compiler (`compileMDL`).
 */
import { type Engine } from "../core/engine.ts";
import type { AnimationSpec } from "../core/generator.ts";
import { MotionValue, type Priority } from "../core/motion-value.ts";
export type Interrupt = "retarget" | "queue" | "ignore" | "snap";
export interface PropertyDef {
    initial: number;
    min?: number | null;
    max?: number | null;
}
export interface TransitionDef {
    from: string;
    to: string;
    event: string;
    spec?: AnimationSpec | null;
    propertySpecs?: Record<string, AnimationSpec>;
    /** Seconds. */
    delays?: Record<string, number>;
    guard?: string | null;
    interrupt?: Interrupt;
}
export interface Relation {
    source: string;
    target: string;
    input: [number, number];
    output: [number, number];
    clamp?: boolean;
}
export interface GraphDef {
    properties: Record<string, PropertyDef>;
    states: Record<string, Record<string, number>>;
    initial: string;
    transitions: TransitionDef[];
    defaultSpec: AnimationSpec;
    relations?: Relation[];
}
export interface GraphDiagnostic {
    severity: "error" | "warning";
    code: string;
    path: string;
    message: string;
}
export type GraphEvent = {
    type: "transitionstart";
    from: string;
    to: string;
    event: string;
} | {
    type: "transitionend";
    to: string;
} | {
    type: "interrupt";
    from: string;
    to: string;
    by: string;
} | {
    type: "ignored";
    event: string;
    reason: string;
} | {
    type: "queued";
    event: string;
};
/** Validation mirroring `GraphDef::validate` in Rust. */
export declare function validateGraph(def: GraphDef): GraphDiagnostic[];
export interface MotionGraphOptions {
    engine?: Engine;
    priority?: Priority;
    name?: string;
}
export declare class MotionGraph {
    readonly engine: Engine;
    readonly name: string;
    def: GraphDef;
    readonly values: Record<string, MotionValue>;
    private goals;
    private settled;
    private active;
    private conditions;
    private pendingEvents;
    private gestures;
    private listeners;
    private order;
    private unsubs;
    private priority;
    /** Number of generator (re)builds — verifies incremental retargeting. */
    rebuilds: number;
    constructor(def: GraphDef, opts?: MotionGraphOptions);
    /** Destination state during a transition, otherwise the settled state. */
    get state(): string;
    get settledState(): string;
    get isTransitioning(): boolean;
    get(prop: string): number;
    snapshot(): Record<string, number>;
    setCondition(name: string, on: boolean): void;
    on(cb: (e: GraphEvent) => void): () => void;
    private emit;
    private clamp;
    private find;
    /** Dispatches an event; returns true when a transition started. */
    send(event: string): boolean;
    private start;
    /** Retargets one property; returns null when its goal is unchanged. */
    private retarget;
    private complete;
    private snapToGoals;
    /** Jumps to a state without animating. */
    jumpTo(state: string): void;
    private applyRelations;
    beginGesture(prop: string): void;
    setGestureValue(prop: string, value: number, velocity?: number): void;
    /**
     * Ends a gesture; dispatches `event` if given (e.g. picked from the release projection).
     * The release velocity carries into the resulting animation.
     */
    endGesture(prop: string, velocity: number, event?: string, spec?: AnimationSpec): void;
    setStateValue(state: string, prop: string, value: number): void;
    addState(name: string, goals: Record<string, number>): void;
    addTransition(t: TransitionDef): void;
    removeTransitions(event: string): number;
    /**
     * Renders graph properties onto an element. `map` renames graph properties to style
     * properties (`{ scrim: "opacity" }`); unmapped properties use their own name.
     */
    bind(el: Element, map?: Record<string, string>): () => void;
    destroy(): void;
}
/** Minimal shape of a compiled plan (see `ExecutionPlan` in umx-compiler). */
export interface CompiledPlan {
    planVersion: number;
    profile: string;
    specs: Array<{
        spec: AnimationSpec;
        compositor?: {
            easing: string;
            durationMs: number;
        } | null;
    }>;
    components: Record<string, {
        role?: string | null;
        priority?: Priority;
        properties: Record<string, PropertyDef>;
        units?: Record<string, string>;
        states: Record<string, Record<string, number>>;
        initial: string;
        defaultSpec: number;
        transitions: Array<{
            from: string;
            to: string;
            event: string;
            spec?: number | null;
            propertySpecs?: Record<string, number>;
            delays?: Record<string, number>;
            guard?: string | null;
            interrupt?: Interrupt;
        }>;
        relations?: Relation[];
        gestures?: Array<{
            kind: string;
            property: string;
            axis: string;
            min: number | null;
            max: number | null;
            rubberBand: number;
            snapPoints: number[];
            snapStates: string[];
            flingThreshold: number;
        }>;
        effects?: string[];
    }>;
    timelines?: Record<string, {
        duration: number;
        entries: Array<{
            component: string;
            property: string;
            start: number;
            duration: number;
            spec: number;
            from: number | null;
            to: number;
        }>;
        labels: Record<string, number>;
    }>;
    effects?: Record<string, unknown>;
    performance?: {
        fidelity: {
            min: number;
            max: number;
            initial: number;
        };
        budgetFraction: number;
    };
    accessibility?: {
        reducedMotion: string;
        maxIntensity: number;
    };
}
/** Builds a GraphDef for a component of a compiled plan. */
export declare function graphDefFromPlan(plan: CompiledPlan, component: string): GraphDef;
export declare function graphFromPlan(plan: CompiledPlan, component: string, opts?: MotionGraphOptions): MotionGraph;
