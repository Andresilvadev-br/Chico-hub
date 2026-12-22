/**
 * Particle & Field engine (optional, decorative). Capacity-bounded structure-of-arrays
 * simulation with fixed-step integration, emitters and force fields, fidelity scaling and a
 * Canvas 2D renderer. Completely inactive (no frames requested) when nothing is alive and
 * no emitter is active. Disabled under reduced motion.
 *
 * Backends: "cpu" (this file, zero download) or "wasm" (the Rust `ParticleField` through
 * `@ultra-motion-x/web/wasm`) — both implement `ParticleBackend`.
 */
import { type Engine, type Tickable } from "../core/engine.ts";
import type { TaskPriority } from "../core/scheduler.ts";
export declare const MAX_PARTICLES = 100000;
export interface EmitterConfig {
    x: number;
    y: number;
    /** particles / second */
    rate: number;
    direction?: number;
    spread?: number;
    speed?: [number, number];
    life?: [number, number];
    size?: [number, number];
    active?: boolean;
}
export type ForceConfig = {
    kind: "gravity";
    x: number;
    y: number;
} | {
    kind: "drag";
    coefficient: number;
} | {
    kind: "point";
    x: number;
    y: number;
    strength: number;
    radius: number;
} | {
    kind: "vortex";
    x: number;
    y: number;
    strength: number;
    radius: number;
} | {
    kind: "turbulence";
    strength: number;
    scale: number;
};
export interface ParticleBackend {
    readonly capacity: number;
    addEmitter(e: Required<EmitterConfig>): number;
    setEmitter(i: number, patch: Partial<EmitterConfig>): void;
    setForces(forces: ForceConfig[]): void;
    burst(i: number, n: number): number;
    setFidelity(f: number): void;
    /** Steps and returns `[x, y, size, alpha] × alive`. */
    step(dt: number): Float32Array;
    readonly idle: boolean;
    dispose(): void;
}
/** Pure TypeScript backend. */
export declare class CpuParticles implements ParticleBackend {
    readonly capacity: number;
    private x;
    private y;
    private vx;
    private vy;
    private age;
    private life;
    private size;
    private out;
    private alive;
    private emitters;
    private forces;
    private fidelity;
    private rng;
    private accumulator;
    readonly stepSize: number;
    constructor(capacity: number, seed?: number);
    get count(): number;
    get idle(): boolean;
    addEmitter(e: Required<EmitterConfig>): number;
    setEmitter(i: number, patch: Partial<EmitterConfig>): void;
    setForces(forces: ForceConfig[]): void;
    setFidelity(f: number): void;
    private spawn;
    burst(i: number, n: number): number;
    private kill;
    private fixed;
    step(dt: number): Float32Array;
    dispose(): void;
}
export interface ParticleSystemOptions {
    engine?: Engine;
    capacity?: number;
    seed?: number;
    backend?: ParticleBackend;
    forces?: ForceConfig[];
    color?: string;
    /** Composite mode for the canvas (e.g. "lighter" for glows). */
    blend?: GlobalCompositeOperation;
}
/** Simulation + Canvas 2D renderer bound to the engine's decorative tick class. */
export declare class ParticleSystem implements Tickable {
    readonly tickPriority: TaskPriority;
    readonly engine: Engine;
    readonly backend: ParticleBackend;
    readonly canvas: HTMLCanvasElement | null;
    private ctx;
    private last;
    private color;
    private blend;
    private buffer;
    frames: number;
    constructor(canvas: HTMLCanvasElement | null, opts?: ParticleSystemOptions);
    emitter(cfg: EmitterConfig): number;
    setEmitter(i: number, patch: Partial<EmitterConfig>): void;
    burst(i: number, n: number): number;
    private wake;
    tick(time: number): boolean;
    get particles(): Float32Array;
    private clear;
    private draw;
    destroy(): void;
}
/** Adapts a `WasmParticles` instance (from `@ultra-motion-x/web/wasm`) to `ParticleBackend`. */
export declare function wasmParticleBackend(w: {
    capacity: number;
    addEmitter(e: {
        x: number;
        y: number;
        rate: number;
        direction: number;
        spread: number;
        speed: [number, number];
        life: [number, number];
        size: [number, number];
    }): number;
    setEmitter(i: number, x: number, y: number, rate: number, active: boolean): void;
    addForce(kind: ForceConfig["kind"], a?: number, b?: number, c?: number, d?: number): void;
    clearForces(): void;
    burst(i: number, n: number): number;
    setFidelity(f: number): void;
    step(dt: number): Float32Array;
    readonly idle: boolean;
    free(): void;
}): ParticleBackend;
