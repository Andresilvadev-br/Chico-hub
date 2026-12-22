/**
 * Luz de estúdio sobre a foto oficial. Não é um modelo 3D: o relevo é estimado pelo contorno da peça e serve só
 * para a luz e uma leve paralaxe acompanharem o cursor. Em repouso o resultado é idêntico à foto.
 */
import { LinearFilter, Mesh, OrthographicCamera, PlaneGeometry, Scene, ShaderMaterial, SRGBColorSpace, Texture, Vector2, WebGLRenderer } from "three";
import { gsap } from "./motion.svelte.ts";

const vertex = `varying vec2 v; void main(){ v = uv; gl_Position = vec4(position.xy * 2.0, 0.0, 1.0); }`;
const fragment = `
varying vec2 v; uniform sampler2D map, depth; uniform vec2 light, tilt, px; uniform float power, ratio;
void main(){
  float d = texture2D(depth, v).a;
  vec2 u = v + tilt * (d - 0.35) * 0.028;
  vec4 c = texture2D(map, u);
  float dx = texture2D(depth, u + vec2(px.x, 0.0)).a - texture2D(depth, u - vec2(px.x, 0.0)).a;
  float dy = texture2D(depth, u + vec2(0.0, px.y)).a - texture2D(depth, u - vec2(0.0, px.y)).a;
  vec3 n = normalize(vec3(-dx * 3.2, -dy * 3.2, 1.0));
  vec3 p = vec3((u - 0.5) * vec2(ratio, 1.0), 0.0);
  vec3 l = normalize(vec3((light - 0.5) * vec2(ratio, 1.0), 0.55) - p);
  vec3 rest = normalize(vec3(0.0, 0.35, 0.9));
  float shade = 1.0 + power * 0.62 * (dot(n, l) - dot(n, rest));
  float spec = pow(max(dot(reflect(-l, n), vec3(0.0, 0.0, 1.0)), 0.0), 26.0) * 0.16 * power;
  gl_FragColor = vec4(c.rgb * shade + spec * c.a, c.a);
}`;

/** Altura estimada: a transparência borrada em três raios forma um volume arredondado. */
function relief(img: HTMLImageElement) {
  const k = 256 / Math.max(img.naturalWidth, img.naturalHeight);
  const c = document.createElement("canvas");
  c.width = Math.max(2, Math.round(img.naturalWidth * k));
  c.height = Math.max(2, Math.round(img.naturalHeight * k));
  const g = c.getContext("2d")!;
  for (const r of [3, 10, 24]) {
    g.filter = `blur(${r}px)`;
    g.globalAlpha = 0.36;
    g.drawImage(img, 0, 0, c.width, c.height);
  }
  g.filter = "none";
  g.globalAlpha = 1;
  g.globalCompositeOperation = "destination-in";
  g.drawImage(img, 0, 0, c.width, c.height);
  return c;
}

export interface Relit { move(nx: number, ny: number): void; rest(done: () => void): void; size(w: number, h: number): void; dispose(): void }

export function relight(canvas: HTMLCanvasElement, img: HTMLImageElement): Relit {
  const gl = new WebGLRenderer({ canvas, alpha: true, antialias: false, premultipliedAlpha: true, powerPreference: "low-power" });
  const map = new Texture(img);
  const d = relief(img);
  const depth = new Texture(d);
  for (const t of [map, depth]) { t.minFilter = LinearFilter; t.generateMipmaps = false; t.premultiplyAlpha = true; t.needsUpdate = true; }
  gl.outputColorSpace = SRGBColorSpace;
  const mat = new ShaderMaterial({
    vertexShader: vertex, fragmentShader: fragment, transparent: true, premultipliedAlpha: true, depthTest: false, depthWrite: false,
    uniforms: { map: { value: map }, depth: { value: depth }, light: { value: new Vector2(0.5, 0.8) }, tilt: { value: new Vector2() }, px: { value: new Vector2(1.5 / d.width, 1.5 / d.height) }, power: { value: 0 }, ratio: { value: img.naturalWidth / img.naturalHeight } },
  });
  const geo = new PlaneGeometry(1, 1);
  const scene = new Scene().add(new Mesh(geo, mat));
  const cam = new OrthographicCamera();
  const at = { lx: 0.5, ly: 0.8, tx: 0, ty: 0, p: 0 };
  let dirty = false, dead = false;
  const paint = () => {
    dirty = false;
    if (dead) return;
    const u = mat.uniforms;
    u.light!.value.set(at.lx, at.ly);
    u.tilt!.value.set(at.tx, at.ty);
    u.power!.value = at.p;
    gl.render(scene, cam);
  };
  // Várias propriedades mudam no mesmo quadro; desenha uma vez só.
  const ask = () => { if (!dirty) { dirty = true; queueMicrotask(paint); } };
  const to = (v: Partial<typeof at>, duration: number, onComplete?: () => void) => gsap.to(at, { ...v, duration, ease: "power3.out", onUpdate: ask, onComplete, overwrite: true });
  return {
    move: (x, y) => void to({ lx: x, ly: 1 - y, tx: (x - 0.5) * 2, ty: (0.5 - y) * 2, p: 1 }, 0.55),
    rest: (done) => void to({ tx: 0, ty: 0, p: 0 }, 0.4, done),
    size(w, h) {
      gl.setSize(Math.min(2400, w), Math.min(2400, h), false);
      paint();
    },
    dispose() {
      dead = true;
      gsap.killTweensOf(at);
      for (const x of [map, depth, mat, geo]) x.dispose();
      gl.dispose();
      gl.forceContextLoss();
    },
  };
}
