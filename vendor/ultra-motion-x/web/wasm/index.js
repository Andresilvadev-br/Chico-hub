/**
 * WebAssembly bridge to the shared Rust core (`sdk/ffi` compiled for wasm32). Provides the
 * MDL compiler, inspection, migrations, the native runtime and the particle field. Loading
 * is lazy and optional: nothing in the main SDK requires it.
 */
var __rewriteRelativeImportExtension = (this && this.__rewriteRelativeImportExtension) || function (path, preserveJsx) {
    if (typeof path === "string" && /^\.\.?\//.test(path)) {
        return path.replace(/\.(tsx)$|((?:\.d)?)((?:\.[^./]+?)?)\.([cm]?)ts$/i, function (m, tsx, d, ext, cm) {
            return tsx ? preserveJsx ? ".jsx" : ".js" : d && (!ext || !cm) ? m : (d + ext + "." + cm.toLowerCase() + "js");
        });
    }
    return path;
};
export class WasmError extends Error {
    code;
    constructor(code, message) {
        super(message);
        this.name = "WasmError";
        this.code = code;
    }
}
const enc = new TextEncoder();
const dec = new TextDecoder();
export class WasmCore {
    x;
    constructor(instance) {
        this.x = instance.exports;
    }
    cstr(ptr) {
        const mem = new Uint8Array(this.x.memory.buffer);
        let end = ptr;
        while (mem[end] !== 0)
            end++;
        return dec.decode(mem.subarray(ptr, end));
    }
    get version() {
        return this.cstr(this.x.umx_version());
    }
    lastError() {
        return new WasmError(this.x.umx_last_error_code(), this.cstr(this.x.umx_last_error_message()));
    }
    /** Calls `fn` with a string copied into wasm memory. */
    withString(s, fn) {
        const bytes = enc.encode(s);
        const ptr = this.x.umx_alloc(bytes.length);
        new Uint8Array(this.x.memory.buffer, ptr, bytes.length).set(bytes);
        try {
            return fn(ptr, bytes.length);
        }
        finally {
            this.x.umx_free(ptr, bytes.length);
        }
    }
    takeString(s) {
        if (!s)
            throw this.lastError();
        const ptr = this.x.umx_string_ptr(s);
        const len = this.x.umx_string_len(s);
        const out = dec.decode(new Uint8Array(this.x.memory.buffer, ptr, len));
        this.x.umx_string_free(s);
        return out;
    }
    compile(doc) {
        const src = typeof doc === "string" ? doc : JSON.stringify(doc);
        return JSON.parse(this.withString(src, (p, l) => this.takeString(this.x.umx_compile(p, l))));
    }
    inspect(doc, mode = "summary") {
        const src = typeof doc === "string" ? doc : JSON.stringify(doc);
        return this.withString(src, (p, l) => this.takeString(this.x.umx_inspect(p, l, mode === "dot" ? 1 : 0)));
    }
    migrate(doc) {
        const src = typeof doc === "string" ? doc : JSON.stringify(doc);
        return JSON.parse(this.withString(src, (p, l) => this.takeString(this.x.umx_migrate(p, l))));
    }
    springPosition(k, c, m, from, to, v0, t) {
        return this.x.umx_spring_position(k, c, m, from, to, v0, t);
    }
    createEngine(fixedStepMs = 0) {
        return new WasmEngine(this, this.x.umx_engine_new(fixedStepMs / 1000));
    }
    createParticles(capacity, seed = 1) {
        const p = this.x.umx_particles_new(capacity, BigInt(seed));
        if (!p)
            throw this.lastError();
        return new WasmParticles(this, p, capacity);
    }
}
/** The Rust runtime driven from JS (deterministic simulations, server-side previews…). */
export class WasmEngine {
    core;
    ptr;
    constructor(core, ptr) {
        this.core = core;
        this.ptr = ptr;
    }
    check(r) {
        if ((typeof r === "bigint" && r === 0n) || (typeof r === "number" && r < 0))
            throw this.core.lastError();
        return r;
    }
    createValue(initial) {
        return this.check(this.core.x.umx_value_create(this.ptr, initial));
    }
    get(h) {
        return this.core.x.umx_value_get(this.ptr, h);
    }
    velocity(h) {
        return this.core.x.umx_value_velocity(this.ptr, h);
    }
    spring(h, to, k = 170, c = 26, m = 1, priority = 2) {
        return this.check(this.core.x.umx_animate_spring(this.ptr, h, to, k, c, m, priority, 0));
    }
    tween(h, to, seconds, bezier = [0.2, 0, 0, 1]) {
        return this.check(this.core.x.umx_animate_tween(this.ptr, h, to, seconds, ...bezier, 2, 0));
    }
    /** Returns true while more frames are needed. */
    frame(timestampMs) {
        return this.check(this.core.x.umx_engine_frame(this.ptr, timestampMs)) === 1;
    }
    advance(dtSeconds) {
        return this.check(this.core.x.umx_engine_advance(this.ptr, dtSeconds)) === 1;
    }
    loadMDL(doc) {
        const src = typeof doc === "string" ? doc : JSON.stringify(doc);
        this.check(this.core.withString(src, (p, l) => this.core.x.umx_engine_load_mdl(this.ptr, p, l)));
    }
    instance(component) {
        return this.check(this.core.withString(component, (p, l) => this.core.x.umx_instance_create(this.ptr, p, l)));
    }
    send(inst, event) {
        return this.check(this.core.withString(event, (p, l) => this.core.x.umx_instance_send(this.ptr, inst, p, l))) === 1;
    }
    instanceValue(inst, prop) {
        return this.core.withString(prop, (p, l) => this.core.x.umx_instance_get(this.ptr, inst, p, l));
    }
    telemetry() {
        return JSON.parse(this.core.takeString(this.core.x.umx_engine_telemetry_json(this.ptr)));
    }
    free() {
        if (this.ptr)
            this.core.x.umx_engine_free(this.ptr);
        this.ptr = 0;
    }
}
export class WasmParticles {
    core;
    ptr;
    capacity;
    constructor(core, ptr, capacity) {
        this.core = core;
        this.ptr = ptr;
        this.capacity = capacity;
    }
    addEmitter(e) {
        return this.core.x.umx_particles_add_emitter(this.ptr, e.x, e.y, e.rate, e.direction, e.spread, e.speed[0], e.speed[1], e.life[0], e.life[1], e.size[0], e.size[1]);
    }
    setEmitter(i, x, y, rate, active) {
        this.core.x.umx_particles_set_emitter(this.ptr, i, x, y, rate, active ? 1 : 0);
    }
    addForce(kind, a = 0, b = 0, c = 0, d = 0) {
        const k = { gravity: 0, drag: 1, point: 2, vortex: 3, turbulence: 4 }[kind];
        this.core.x.umx_particles_add_force(this.ptr, k, a, b, c, d);
    }
    clearForces() {
        this.core.x.umx_particles_clear_forces(this.ptr);
    }
    burst(i, n) {
        return this.core.x.umx_particles_burst(this.ptr, i, n);
    }
    setFidelity(f) {
        this.core.x.umx_particles_set_fidelity(this.ptr, f);
    }
    /** Steps and returns a view `[x, y, size, alpha] × alive` (valid until the next call). */
    step(dtSeconds) {
        const n = this.core.x.umx_particles_step(this.ptr, dtSeconds);
        return new Float32Array(this.core.x.memory.buffer, this.core.x.umx_particles_buffer(this.ptr), n * 4);
    }
    get idle() {
        return this.core.x.umx_particles_is_idle(this.ptr) === 1;
    }
    free() {
        if (this.ptr)
            this.core.x.umx_particles_free(this.ptr);
        this.ptr = 0;
    }
}
let cached = null;
/**
 * Loads the core. `source` may be a URL, a path (Node), bytes or a Response. Defaults to the
 * `ultra_motion_x.wasm` shipped with this package.
 */
export function loadCore(source) {
    if (!source && cached)
        return cached;
    const p = (async () => {
        let bytes;
        const src = source ?? new URL("../../wasm/ultra_motion_x.wasm", import.meta.url);
        if (src instanceof ArrayBuffer || src instanceof Uint8Array)
            bytes = src;
        else if (typeof Response !== "undefined" && src instanceof Response)
            bytes = await src.arrayBuffer();
        else {
            const url = src instanceof URL
                ? src
                : new URL(String(src), typeof location !== "undefined" ? location.href : `file://${process.cwd()}/`);
            if (url.protocol === "file:") {
                const fs = await import(__rewriteRelativeImportExtension(/* @vite-ignore */ "node:fs/promises"));
                bytes = await fs.readFile(url);
            }
            else {
                const res = await fetch(url);
                if (!res.ok)
                    throw new Error(`failed to fetch ${url}: ${res.status}`);
                bytes = await res.arrayBuffer();
            }
        }
        const { instance } = await WebAssembly.instantiate(bytes, {});
        const core = new WasmCore(instance);
        if (core.x.umx_abi_version() !== 1)
            throw new Error(`unsupported ABI version ${core.x.umx_abi_version()}`);
        return core;
    })();
    if (!source)
        cached = p;
    return p;
}
