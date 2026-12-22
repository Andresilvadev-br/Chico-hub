/** Modelo 3D do aparelho: girar, aproximar, tocar nas peças e abrir. Só desenha quando algo muda. */
import {
  ACESFilmicToneMapping, Box3, Color, DirectionalLight, DoubleSide, Group, Mesh, MeshStandardMaterial, type Object3D, PerspectiveCamera, PMREMGenerator, Raycaster, Scene, SRGBColorSpace, Vector2, Vector3, WebGLRenderer,
} from "three";
import { RoomEnvironment } from "three/examples/jsm/environments/RoomEnvironment.js";
import { GLTFLoader } from "three/examples/jsm/loaders/GLTFLoader.js";
import { D, gsap, motion } from "./motion.svelte.ts";
import { fileOf, type Skin } from "./models.ts";

export interface View {
  size(): void;
  skin(s: Skin): void;
  open(on: boolean): void;
  zoom(k: number): void;
  home(): void;
  dispose(): void;
}
interface Hooks { keyboard: boolean; accent: string; onhover(id: string | null): void; onpick(id: string): void; onzoom(z: number): void; onlost(): void }

/* Para onde cada peça sai ao abrir o aparelho, em cm: direita, cima, frente. O prefixo mais longo vale. */
type V3 = [number, number, number];
const MOUSE: Record<string, V3> = {
  tecla_: [0, 8.6, 0.6], roda_: [0, 5.6, 0.3], lateral_: [-2.6, 4.4, 0], casco: [0, 3.6, 0], led: [0, 4.6, 0], marca: [0, 3.6, 0], usb_: [0, 3.3, 1.6], ponte: [0, 6, 0.6], botao_: [-2.6, 4.4, 0], botao_dpi: [0, 9.2, 0.4], botao_modo: [0, 0, 0],
  friso: [0, 5.4, 0], traseira: [0, 4.4, -1.2], lateral_direita: [3, 2.2, 0], lateral_esquerda: [-2.2, 2.2, 0], queixo: [0, 2, 1.8], miolo: [0, 1.6, 0], marca_tampa: [0, 0, 0], marca_base: [0, 0, 0],
};
const BOARD: Record<string, V3> = { tecla_: [0, 7.2, 0], capa_: [0, 4, 0], switches: [0, 4.4, 0], hastes: [0, 5, 0], placa: [0, 2.4, 0] };

export async function model3d(canvas: HTMLCanvasElement, id: string, first: Skin, h: Hooks): Promise<View> {
  const gl = new WebGLRenderer({ canvas, alpha: true, antialias: true, powerPreference: "low-power" });
  gl.toneMapping = ACESFilmicToneMapping;
  gl.toneMappingExposure = 1.05;
  gl.outputColorSpace = SRGBColorSpace;
  const scene = new Scene();
  const pm = new PMREMGenerator(gl), room = new RoomEnvironment();
  const env = pm.fromScene(room, 0.03);
  room.dispose();
  pm.dispose();
  scene.environment = env.texture;
  scene.environmentIntensity = 0.62;
  const cam = new PerspectiveCamera(24, 1, 1, 400);
  const key = new DirectionalLight(0xffffff, 1.9), rim = new DirectionalLight(0xaec6ff, 1.3);
  key.position.set(-8, 16, h.keyboard ? -9 : 9);
  rim.position.set(12, 7, h.keyboard ? 14 : -14);
  // As luzes acompanham a câmera: a parte de baixo também fica visível.
  cam.add(key, rim);
  scene.add(cam);

  const root = new Group();
  try {
    root.add((await new GLTFLoader().loadAsync(fileOf(id))).scene);
  } catch (e) { env.dispose(); gl.dispose(); gl.forceContextLoss(); throw e; }
  const box = new Box3().setFromObject(root), mid = box.getCenter(new Vector3());
  root.position.sub(mid);
  scene.add(root);
  root.updateMatrixWorld(true);

  const meshes: Mesh[] = [];
  root.traverse((o) => { if (o instanceof Mesh) { meshes.push(o); if (!o.name) o.name = o.parent?.name ?? ""; } });
  const nameOf = (o: Object3D): string => { let p: Object3D | null = o; while (p && !p.name) p = p.parent; return p?.name ?? ""; };
  // Legendas e guias se movem junto com a tecla.
  const byName = new Map(meshes.map((m) => [m.name, m]));
  if (h.keyboard) for (const m of meshes) {
    const k = m.name.match(/^(?:letra|funcao|guia)_(.+)$/)?.[1];
    const cap = k && (byName.get(`tecla_${k}`) ?? byName.get(`tecla_${k.replace(/_[^_]+$/, "")}`));
    if (cap) cap.attach(m);
  }
  const ownerOf = (o: Object3D) => { let p: Object3D = o; while (p.parent instanceof Mesh) p = p.parent; return p; };
  const parts = meshes.filter((m) => !(m.parent instanceof Mesh)).map((m) => ({ m, at: m.position.clone(), out: exit(m.name) }));
  function exit(n: string): V3 {
    const T = h.keyboard ? BOARD : MOUSE;
    if (h.keyboard && byName.has("capa_nome") && /^(marca|led_|sinal_)/.test(n)) return T.capa_!;
    return T[Object.keys(T).filter((k) => n.startsWith(k)).sort((a, b) => b.length - a.length)[0] ?? ""] ?? [0, 0, 0];
  }

  /* Enquadramento: a distância em que a peça cabe em qualquer giro, fechada e aberta, medida na própria geometria. */
  const closed = new Box3(), opened = new Box3(), tmp = new Box3();
  for (const p of parts) {
    tmp.setFromObject(p.m);
    closed.union(tmp);
    opened.union(tmp.translate(new Vector3(...p.out)));
  }
  const mid1 = opened.getCenter(new Vector3());
  const span = [closed, opened].map((b) => b.getSize(new Vector3()).multiplyScalar(0.5));
  let far = [40, 60];
  function fit() {
    const v = Math.tan((cam.fov * Math.PI) / 360), u = v * cam.aspect;
    far = span.map((s) => {
      let d = 0;
      for (const yaw of [0, 0.42, 0.8, 1.57]) for (const pitch of [0.1, 0.56, 0.9, 1.45]) {
        const [sy, cy, sp, cp] = [Math.sin(yaw), Math.cos(yaw), Math.sin(pitch), Math.cos(pitch)];
        for (const i of [1, -1]) for (const k of [1, -1]) for (const j of [1, -1]) {
          const x = i * s.x, y = j * s.y, z = k * s.z, g = x * sy + z * cy;
          d = Math.max(d, Math.abs(x * cy - z * sy) / u + g * cp + y * sp, Math.abs(y * cp - g * sp) / v + g * cp + y * sp);
        }
      }
      return d * 1.03;
    });
  }

  const mats = new Map<string, MeshStandardMaterial>();
  for (const m of meshes) {
    const n = (m.material as MeshStandardMaterial).name;
    if (!mats.has(n)) mats.set(n, new MeshStandardMaterial({ name: n, side: DoubleSide }));
    m.material = mats.get(n)!;
  }
  const lum = (c: string) => { const k = new Color(c); return 0.2126 * k.r + 0.7152 * k.g + 0.0722 * k.b; };
  function skin(s: Skin) {
    const cap = s.pbt ?? s.tecla ?? s.abs_tecla ?? s.pbt_2;
    // Aparelho claro recebe menos luz: sem isso o branco estoura e os vincos somem.
    const body = lum((cap ?? s.plastico_casco ?? s.casco ?? s.lateral ?? Object.values(s)[0]!).cor);
    gl.toneMappingExposure = 1.35 - 0.8 * Math.min(1, body);
    for (const [n, m] of mats) {
      const v = s[n];
      if (!v) continue;
      // Legenda que se ilumina no aparelho aparece apagada: o aplicativo não sabe a cor em uso.
      const dark = v.luz && n.startsWith("letra") && cap && lum(cap.cor) < 0.1;
      m.color.set(dark ? "#cdd1d8" : v.luz && n === "switch" ? "#565b64" : v.cor);
      m.roughness = Math.max(0.12, v.rug);
      m.metalness = v.metal;
      m.emissive.set(v.brilho ? v.cor : "#000");
      m.emissiveIntensity = v.brilho ? Math.min(0.9, v.brilho) : 0;
    }
    ask();
  }

  const yaw0 = h.keyboard ? Math.PI + 0.42 : 0.6, pitch0 = h.keyboard ? 0.72 : 0.56;
  const at = { yaw: yaw0 - (motion.off ? 0 : 0.9), pitch: pitch0, zoom: 1, open: 0 };
  let dirty = false, dead = false, grab = false;
  function draw() {
    dirty = false;
    if (dead) return;
    for (const p of parts) p.m.position.set(p.at.x, p.at.y, p.at.z).add(shift.set(...p.out).multiplyScalar(at.open)).add(press.get(p.m) ?? zero);
    const d = (far[0]! + (far[1]! - far[0]!) * at.open) / at.zoom, c = Math.cos(at.pitch);
    look.copy(mid1).multiplyScalar(at.open);
    cam.position.set(Math.sin(at.yaw) * c, Math.sin(at.pitch), Math.cos(at.yaw) * c).multiplyScalar(d).add(look);
    cam.lookAt(look);
    gl.render(scene, cam);
  }
  const look = new Vector3(), shift = new Vector3(), zero = new Vector3();
  const press = new Map<Object3D, Vector3>();
  const ask = () => { if (!dirty && !dead) { dirty = true; requestAnimationFrame(draw); } };
  const to = (v: Partial<typeof at>, duration: number, ease = "power3.out") => gsap.to(at, { ...v, duration: motion.d(duration), ease, onUpdate: ask, onComplete: ask, overwrite: "auto" });
  const tilt = (p: number) => Math.min(1.45, Math.max(-1.45, p));

  const ray = new Raycaster(), ndc = new Vector2();
  function hit(e: PointerEvent): Mesh | null {
    const b = canvas.getBoundingClientRect();
    ray.setFromCamera(ndc.set(((e.clientX - b.left) / b.width) * 2 - 1, 1 - ((e.clientY - b.top) / b.height) * 2), cam);
    const o = ray.intersectObjects(meshes, false)[0]?.object;
    return o ? (ownerOf(o) as Mesh) : null;
  }
  // Destaque: cópia do material com o tom de realce, trocada só na peça apontada.
  let over: Mesh | null = null, own: Mesh["material"] | null = null;
  const glow = new MeshStandardMaterial();
  function mark(m: Mesh | null) {
    if (m === over) return;
    if (over && own) over.material = own;
    over = m;
    if (m) {
      own = m.material;
      glow.copy(own as MeshStandardMaterial);
      glow.emissive.set(h.accent);
      glow.emissiveIntensity = 0.32;
      m.material = glow;
    }
    canvas.style.cursor = m ? "pointer" : "grab";
    h.onhover(m ? nameOf(m) : null);
    ask();
  }
  let last = { x: 0, y: 0, t: 0 }, speed = { x: 0, y: 0 }, moved = 0, looking = 0;
  const down = (e: PointerEvent) => {
    if (e.button !== 0) return;
    gsap.killTweensOf(at, "yaw,pitch");
    grab = true; moved = 0; speed = { x: 0, y: 0 };
    last = { x: e.clientX, y: e.clientY, t: e.timeStamp };
    canvas.setPointerCapture(e.pointerId);
  };
  const move = (e: PointerEvent) => {
    if (!grab) {
      if (e.pointerType === "touch") return;
      // Procurar a peça sob o cursor no máximo uma vez por quadro.
      cancelAnimationFrame(looking);
      looking = requestAnimationFrame(() => { if (!dead) mark(hit(e)); });
      return;
    }
    const dx = e.clientX - last.x, dy = e.clientY - last.y, dt = Math.max(1, e.timeStamp - last.t);
    moved += Math.abs(dx) + Math.abs(dy);
    if (moved > 4) { mark(null); canvas.style.cursor = "grabbing"; }
    speed = { x: dx / dt, y: dy / dt };
    last = { x: e.clientX, y: e.clientY, t: e.timeStamp };
    at.yaw -= dx * 0.0085;
    at.pitch = tilt(at.pitch + dy * 0.0075);
    ask();
  };
  const up = (e: PointerEvent) => {
    if (!grab) return;
    grab = false;
    canvas.style.cursor = "grab";
    if (moved <= 4) {
      const m = hit(e);
      if (!m) return;
      const v = press.get(m) ?? new Vector3();
      press.set(m, v);
      if (/^(tecla|lateral|botao)_/.test(m.name) && !motion.off) gsap.fromTo(v, { y: 0 }, { y: h.keyboard ? -0.3 : -0.07, duration: D.press, yoyo: true, repeat: 1, ease: "power2.out", onUpdate: ask, onComplete: () => { press.delete(m); ask(); } });
      h.onpick(nameOf(m));
    } else if (e.timeStamp - last.t < 60 && !motion.off) to({ yaw: at.yaw - speed.x * 1.5, pitch: tilt(at.pitch + speed.y * 1.1) }, 1.1);
  };
  const leave = () => { cancelAnimationFrame(looking); if (!grab) mark(null); };
  const wheel = (e: WheelEvent) => { e.preventDefault(); e.stopPropagation(); api.zoom(e.deltaY < 0 ? 1.15 : 1 / 1.15); };
  const keys = (e: KeyboardEvent) => {
    const k = { ArrowLeft: [-0.3, 0], ArrowRight: [0.3, 0], ArrowUp: [0, 0.25], ArrowDown: [0, -0.25] }[e.key];
    if (k) to({ yaw: at.yaw + k[0]!, pitch: tilt(at.pitch + k[1]!) }, 0.35);
    else if (e.key === "+" || e.key === "=") api.zoom(1.2);
    else if (e.key === "-") api.zoom(1 / 1.2);
    else return;
    e.preventDefault();
  };
  const lost = () => { if (!dead) h.onlost(); };
  let zoom = 1;
  const api: View = {
    size() {
      const w = canvas.clientWidth, t = canvas.clientHeight;
      if (!w || !t || dead) return;
      gl.setPixelRatio(Math.min(devicePixelRatio, motion.at("high") ? 2 : 1.25));
      gl.setSize(w, t, false);
      cam.aspect = w / t;
      cam.updateProjectionMatrix();
      fit();
      draw();
    },
    skin,
    open(on) { if (on !== !!at.open) to({ open: on ? 1 : 0, ...(on ? { pitch: h.keyboard ? 0.5 : 0.3 } : { pitch: pitch0 }) }, 0.9, "move"); },
    zoom(k) { zoom = Math.min(4, Math.max(1, zoom * k)); if (zoom < 1.03) zoom = 1; to({ zoom }, 0.35); h.onzoom(zoom); },
    home() { zoom = 1; h.onzoom(1); const turn = Math.round((at.yaw - yaw0) / (2 * Math.PI)) * 2 * Math.PI; to({ yaw: yaw0 + turn, pitch: pitch0, zoom: 1 }, 0.7); },
    dispose() {
      dead = true;
      cancelAnimationFrame(looking);
      gsap.killTweensOf(at);
      for (const v of press.values()) gsap.killTweensOf(v);
      canvas.removeEventListener("pointerdown", down); canvas.removeEventListener("pointermove", move); canvas.removeEventListener("pointerup", up); canvas.removeEventListener("pointercancel", up);
      canvas.removeEventListener("pointerleave", leave); canvas.removeEventListener("wheel", wheel); canvas.removeEventListener("keydown", keys); canvas.removeEventListener("dblclick", api.home);
      canvas.removeEventListener("webglcontextlost", lost);
      for (const m of meshes) m.geometry.dispose();
      for (const m of mats.values()) m.dispose();
      glow.dispose();
      env.dispose();
      gl.dispose();
      gl.forceContextLoss();
    },
  };
  canvas.addEventListener("pointerdown", down); canvas.addEventListener("pointermove", move); canvas.addEventListener("pointerup", up); canvas.addEventListener("pointercancel", up);
  canvas.addEventListener("pointerleave", leave); canvas.addEventListener("wheel", wheel, { passive: false }); canvas.addEventListener("keydown", keys); canvas.addEventListener("dblclick", api.home);
  canvas.addEventListener("webglcontextlost", lost);
  skin(first);
  api.size();
  to({ yaw: yaw0 }, 1.1);
  return api;
}
