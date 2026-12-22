/** Teclado virtual em 3D: teclas separadas, luz por tecla e pressão física. Só desenha quando algo muda. */
import {
  ACESFilmicToneMapping, AdditiveBlending, CanvasTexture, Color, DirectionalLight, HemisphereLight, InstancedBufferAttribute, InstancedMesh, Matrix4, Mesh, MeshStandardMaterial,
  PerspectiveCamera, PlaneGeometry, Raycaster, Scene, ShaderMaterial, SRGBColorSpace, Vector2, WebGLRenderer,
} from "three";
import { RoundedBoxGeometry } from "three/examples/jsm/geometries/RoundedBoxGeometry.js";
import { type Cap, caps } from "./keys.ts";
import { gsap, loop, motion } from "./motion.svelte.ts";

export type Paint = (k: Cap, i: number, t: number, out: Color) => void;
export interface Board {
  /** `alive`: a luz muda com o tempo e precisa ser redesenhada a cada quadro. */
  paint(f: Paint, alive: boolean): void;
  press(scan: number, down: boolean): void;
  size(): void;
  dispose(): void;
}

const LIFT = 0.3;
const glowVertex = `attribute vec3 tone; varying vec3 c; varying vec2 v; void main(){ c = tone; v = uv; gl_Position = projectionMatrix * modelViewMatrix * instanceMatrix * vec4(position, 1.0); }`;
const glowFragment = `varying vec3 c; varying vec2 v; void main(){ vec2 d = abs(v - 0.5) * 2.0; float a = (1.0 - smoothstep(0.55, 1.0, d.x)) * (1.0 - smoothstep(0.55, 1.0, d.y)); gl_FragColor = vec4(c * a, a); }`;
const textVertex = `attribute vec3 tone; attribute vec2 cell; varying vec3 c; varying vec2 v; uniform vec2 grid; void main(){ c = tone; v = (uv + cell) / grid; gl_Position = projectionMatrix * modelViewMatrix * instanceMatrix * vec4(position, 1.0); }`;
const textFragment = `varying vec3 c; varying vec2 v; uniform sampler2D map; void main(){ float a = texture2D(map, v).a; if (a < 0.02) discard; gl_FragColor = vec4(c, a); }`;

export function board(canvas: HTMLCanvasElement, layout: string, dark: boolean, onpick: (k: Cap | null, down: boolean) => void): Board {
  const { list, w: W, h: H } = caps(layout);
  const n = list.length;
  const gl = new WebGLRenderer({ canvas, alpha: true, antialias: true, powerPreference: "low-power" });
  gl.toneMapping = ACESFilmicToneMapping;
  gl.outputColorSpace = SRGBColorSpace;
  const scene = new Scene();
  const cam = new PerspectiveCamera(26, 2, 0.1, 100);
  scene.add(new HemisphereLight(dark ? 0xbfd0ff : 0xffffff, 0x0a0c10, dark ? 1.5 : 2.6));
  const key = new DirectionalLight(0xffffff, dark ? 2.4 : 2.8);
  key.position.set(-6, 10, 5);
  const rim = new DirectionalLight(0x6f9bff, dark ? 1.4 : 0.5);
  rim.position.set(8, 4, -8);
  scene.add(key, rim);

  const metal = new MeshStandardMaterial({ color: dark ? 0x15181d : 0xaab1bd, metalness: 0.75, roughness: 0.42 });
  const base = new Mesh(new RoundedBoxGeometry(W + 0.5, 0.36, H + 0.5, 4, 0.16), metal);
  base.position.y = -0.2;
  scene.add(base);

  const skin = new MeshStandardMaterial({ color: 0xffffff, roughness: 0.58, metalness: 0.08 });
  const x = (k: Cap) => k.x + k.w / 2 - W / 2;
  const z = (k: Cap) => k.y + 0.5 - H / 2;
  /* Uma malha instanciada por largura de tecla: esticar uma só deformaria os cantos. */
  const sets = new Map<number, InstancedMesh>();
  const slot = list.map((k) => ({ w: k.w, i: list.filter((o) => o.w === k.w).indexOf(k) }));
  for (const w of new Set(list.map((k) => k.w))) {
    const m = new InstancedMesh(new RoundedBoxGeometry(w - 0.09, 0.4, 0.91, 3, 0.09), skin, list.filter((k) => k.w === w).length);
    m.userData.keys = list.filter((k) => k.w === w);
    sets.set(w, m);
    scene.add(m);
  }

  // Legendas: um atlas só, uma célula por tecla.
  const cols = 12, rowsN = Math.ceil(n / cols), px = 96;
  const atlas = document.createElement("canvas");
  atlas.width = cols * px;
  atlas.height = rowsN * px;
  const g = atlas.getContext("2d")!;
  g.fillStyle = "#fff";
  g.textAlign = "center";
  g.textBaseline = "middle";
  const cell = new Float32Array(n * 2);
  list.forEach((k, i) => {
    const cx = i % cols, cy = Math.floor(i / cols);
    g.font = `620 ${k.label.length > 3 ? 27 : k.label.length > 1 ? 32 : 44}px "Archivo Variable", sans-serif`;
    g.fillText(k.label, (cx + 0.5) * px, (cy + 0.52) * px, px * 0.94);
    cell.set([cx, rowsN - 1 - cy], i * 2);
  });
  const map = new CanvasTexture(atlas);
  map.anisotropy = gl.capabilities.getMaxAnisotropy();
  const flat = () => { const p = new PlaneGeometry(1, 1); p.rotateX(-Math.PI / 2); return p; };
  const tones = new Float32Array(n * 3), inks = new Float32Array(n * 3);
  const glowTone = new InstancedBufferAttribute(tones, 3), inkTone = new InstancedBufferAttribute(inks, 3);
  const glowGeo = flat().setAttribute("tone", glowTone);
  const glow = new InstancedMesh(glowGeo, new ShaderMaterial({ vertexShader: glowVertex, fragmentShader: glowFragment, transparent: true, depthWrite: false, blending: AdditiveBlending }), n);
  const textGeo = flat().setAttribute("tone", inkTone).setAttribute("cell", new InstancedBufferAttribute(cell, 2));
  const text = new InstancedMesh(textGeo, new ShaderMaterial({ vertexShader: textVertex, fragmentShader: textFragment, transparent: true, depthWrite: false, uniforms: { map: { value: map }, grid: { value: new Vector2(cols, rowsN) } } }), n);
  glow.frustumCulled = text.frustumCulled = false;
  scene.add(glow, text);

  const m = new Matrix4();
  const down = list.map(() => ({ v: 0 }));
  function pose(i: number) {
    const k = list[i]!, y = LIFT - down[i]!.v * 0.17;
    sets.get(k.w)!.setMatrixAt(slot[i]!.i, m.makeTranslation(x(k), y, z(k)));
    sets.get(k.w)!.instanceMatrix.needsUpdate = true;
    text.setMatrixAt(i, m.makeScale(0.6, 1, 0.6).setPosition(x(k), y + 0.206, z(k)));
    text.instanceMatrix.needsUpdate = true;
  }
  list.forEach((k, i) => {
    glow.setMatrixAt(i, m.makeScale(k.w + 0.5, 1, 1.5).setPosition(x(k), 0.02, z(k)));
    pose(i);
  });

  let f: Paint = (_k, _i, _t, c) => c.set(dark ? 0xd7dde8 : 0x30353e);
  let stop: (() => void) | null = null;
  let dead = false, asked = false;
  const c = new Color(), body = new Color(), skinColor = new Color(dark ? 0x22262d : 0xeef0f4);
  function dye(t: number) {
    list.forEach((k, i) => {
      f(k, i, t, c);
      const p = down[i]!.v;
      c.toArray(tones, i * 3);
      // A legenda nunca some: mesmo com a luz apagada continua legível.
      const lum = Math.max(c.r, c.g, c.b);
      if (dark) { const k = 0.34 + lum * 0.42; inks.set([c.r * 0.55 + k, c.g * 0.55 + k, c.b * 0.55 + k], i * 3); }
      else inks.set([c.r * 0.5 * lum, c.g * 0.5 * lum, c.b * 0.5 * lum], i * 3);
      sets.get(k.w)!.setColorAt(slot[i]!.i, body.copy(skinColor).lerp(c, 0.07 + p * 0.5));
    });
    glowTone.needsUpdate = inkTone.needsUpdate = true;
    for (const s of sets.values()) if (s.instanceColor) s.instanceColor.needsUpdate = true;
  }
  let time = 0;
  const draw = () => { asked = false; if (!dead) { dye(time); gl.render(scene, cam); } };
  const ask = () => { if (!asked && !stop) { asked = true; requestAnimationFrame(draw); } };

  function press(i: number, on: boolean) {
    gsap.to(down[i]!, { v: on ? 1 : 0, duration: motion.d(on ? 0.06 : 0.2), ease: on ? "power2.out" : "pop", onUpdate: () => { pose(i); ask(); } });
  }
  const ray = new Raycaster(), at = new Vector2();
  let held = -1;
  const pick = (e: PointerEvent) => {
    const r = canvas.getBoundingClientRect();
    at.set(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2);
    ray.setFromCamera(at, cam);
    const hit = ray.intersectObjects([...sets.values()], false)[0];
    return hit ? list.indexOf((hit.object.userData.keys as Cap[])[hit.instanceId!]!) : -1;
  };
  const onDown = (e: PointerEvent) => { held = pick(e); if (held >= 0) { canvas.setPointerCapture(e.pointerId); press(held, true); onpick(list[held]!, true); } };
  const onUp = () => { if (held >= 0) { press(held, false); onpick(list[held]!, false); held = -1; } };
  const onMove = (e: PointerEvent) => { if (held < 0) canvas.style.cursor = pick(e) >= 0 ? "pointer" : ""; };
  canvas.addEventListener("pointerdown", onDown);
  canvas.addEventListener("pointerup", onUp);
  canvas.addEventListener("pointercancel", onUp);
  canvas.addEventListener("pointermove", onMove);

  return {
    paint(next, alive) {
      f = next;
      if (alive && !motion.off) stop ??= loop((t) => { time = t; if (!motion.asleep) draw(); });
      else { stop?.(); stop = null; ask(); }
    },
    press(scan, on) { const i = list.findIndex((k) => k.scan === scan); if (i >= 0) press(i, on); },
    size() {
      const w = canvas.clientWidth, h = canvas.clientHeight;
      if (!w || !h) return;
      gl.setPixelRatio(Math.min(devicePixelRatio, motion.at("high") ? 2 : 1));
      gl.setSize(w, h, false);
      cam.aspect = w / h;
      const half = Math.tan((cam.fov * Math.PI) / 360);
      const dist = Math.max((W + 1) / 2 / (half * cam.aspect), (H + 1.2) / 2 / half);
      cam.position.set(0, dist * 0.93, dist * 0.42);
      cam.lookAt(0, 0, 0.12);
      cam.updateProjectionMatrix();
      ask();
    },
    dispose() {
      dead = true;
      stop?.();
      for (const d of down) gsap.killTweensOf(d);
      scene.traverse((o) => { const q = o as Mesh; q.geometry?.dispose(); for (const mt of [q.material].flat()) mt?.dispose(); if (o instanceof InstancedMesh) o.dispose(); });
      map.dispose();
      gl.dispose();
      gl.forceContextLoss();
    },
  };
}
