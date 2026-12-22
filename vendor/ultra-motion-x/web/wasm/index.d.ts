/**
 * WebAssembly bridge to the shared Rust core (`sdk/ffi` compiled for wasm32). Provides the
 * MDL compiler, inspection, migrations, the native runtime and the particle field. Loading
 * is lazy and optional: nothing in the main SDK requires it.
 */
export interface Diagnostic {
    severity: "error" | "warning" | "info";
    code: string;
    path: string;
    message: string;
}
export interface CompileOutput<Plan = unknown> {
    ok: boolean;
    plan: Plan | null;
    diagnostics: Diagnostic[];
    migratedFrom: string | null;
}
interface Exports {
    memory: WebAssembly.Memory;
    umx_alloc(len: number): number;
    umx_free(ptr: number, len: number): void;
    umx_string_ptr(s: number): number;
    umx_string_len(s: number): number;
    umx_string_free(s: number): void;
    umx_version(): number;
    umx_abi_version(): number;
    umx_last_error_code(): number;
    umx_last_error_message(): number;
    umx_compile(ptr: number, len: number): number;
    umx_inspect(ptr: number, len: number, mode: number): number;
    umx_migrate(ptr: number, len: number): number;
    umx_engine_new(fixedStep: number): number;
    umx_engine_free(e: number): void;
    umx_engine_frame(e: number, ts: number): number;
    umx_engine_advance(e: number, dt: number): number;
    umx_engine_set_reduced_motion(e: number, on: number): number;
    umx_engine_telemetry_json(e: number): number;
    umx_engine_load_mdl(e: number, ptr: number, len: number): number;
    umx_value_create(e: number, v: number): bigint;
    umx_value_get(e: number, h: bigint): number;
    umx_value_velocity(e: number, h: bigint): number;
    umx_value_set(e: number, h: bigint, v: number, vel: number): number;
    umx_value_destroy(e: number, h: bigint): number;
    umx_animate_spring(e: number, h: bigint, to: number, k: number, c: number, m: number, p: number, pol: number): bigint;
    umx_animate_tween(e: number, h: bigint, to: number, d: number, x1: number, y1: number, x2: number, y2: number, p: number, pol: number): bigint;
    umx_instance_create(e: number, ptr: number, len: number): bigint;
    umx_instance_send(e: number, h: bigint, ptr: number, len: number): number;
    umx_instance_get(e: number, h: bigint, ptr: number, len: number): number;
    umx_spring_position(k: number, c: number, m: number, from: number, to: number, v0: number, t: number): number;
    umx_spring_velocity(k: number, c: number, m: number, from: number, to: number, v0: number, t: number): number;
    umx_spring_finish_time(k: number, c: number, m: number, from: number, to: number, v0: number): number;
    umx_particles_new(capacity: number, seed: bigint): number;
    umx_particles_free(p: number): void;
    umx_particles_add_emitter(p: number, x: number, y: number, rate: number, dir: number, spread: number, smin: number, smax: number, lmin: number, lmax: number, zmin: number, zmax: number): number;
    umx_particles_set_emitter(p: number, i: number, x: number, y: number, rate: number, active: number): number;
    umx_particles_add_force(p: number, kind: number, a: number, b: number, c: number, d: number): number;
    umx_particles_clear_forces(p: number): void;
    umx_particles_burst(p: number, i: number, n: number): number;
    umx_particles_set_fidelity(p: number, f: number): void;
    umx_particles_step(p: number, dt: number): number;
    umx_particles_buffer(p: number): number;
    umx_particles_is_idle(p: number): number;
}
export declare class WasmError extends Error {
    readonly code: number;
    constructor(code: number, message: string);
}
export declare class WasmCore {
    readonly x: Exports;
    constructor(instance: WebAssembly.Instance);
    private cstr;
    get version(): string;
    lastError(): WasmError;
    /** Calls `fn` with a string copied into wasm memory. */
    withString<T>(s: string, fn: (ptr: number, len: number) => T): T;
    takeString(s: number): string;
    compile<Plan = unknown>(doc: string | object): CompileOutput<Plan>;
    inspect(doc: string | object, mode?: "summary" | "dot"): string;
    migrate(doc: string | object): {
        ok: boolean;
        document?: unknown;
        from?: string | null;
        diagnostics: Diagnostic[];
    };
    springPosition(k: number, c: number, m: number, from: number, to: number, v0: number, t: number): number;
    createEngine(fixedStepMs?: number): WasmEngine;
    createParticles(capacity: number, seed?: number): WasmParticles;
}
/** The Rust runtime driven from JS (deterministic simulations, server-side previews…). */
export declare class WasmEngine {
    private core;
    private ptr;
    constructor(core: WasmCore, ptr: number);
    private check;
    createValue(initial: number): bigint;
    get(h: bigint): number;
    velocity(h: bigint): number;
    spring(h: bigint, to: number, k?: number, c?: number, m?: number, priority?: number): bigint;
    tween(h: bigint, to: number, seconds: number, bezier?: [number, number, number, number]): bigint;
    /** Returns true while more frames are needed. */
    frame(timestampMs: number): boolean;
    advance(dtSeconds: number): boolean;
    loadMDL(doc: string | object): void;
    instance(component: string): bigint;
    send(inst: bigint, event: string): boolean;
    instanceValue(inst: bigint, prop: string): number;
    telemetry(): unknown;
    free(): void;
}
export declare class WasmParticles {
    private core;
    private ptr;
    readonly capacity: number;
    constructor(core: WasmCore, ptr: number, capacity: number);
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
    addForce(kind: "gravity" | "drag" | "point" | "vortex" | "turbulence", a?: number, b?: number, c?: number, d?: number): void;
    clearForces(): void;
    burst(i: number, n: number): number;
    setFidelity(f: number): void;
    /** Steps and returns a view `[x, y, size, alpha] × alive` (valid until the next call). */
    step(dtSeconds: number): Float32Array;
    get idle(): boolean;
    free(): void;
}
/**
 * Loads the core. `source` may be a URL, a path (Node), bytes or a Response. Defaults to the
 * `ultra_motion_x.wasm` shipped with this package.
 */
export declare function loadCore(source?: string | URL | ArrayBuffer | Uint8Array | Response): Promise<WasmCore>;
export {};
