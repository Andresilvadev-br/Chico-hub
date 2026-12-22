/**
 * Mouse em 3D a partir das fotos oficiais: a forma vem das silhuetas de cima e dos lados,
 * e a superfície é a própria foto projetada. Nada é desenhado à mão; o que as fotos não mostram
 * (a curva entre o topo e a lateral) é uma transição suave entre as duas medidas.
 */
import { BufferAttribute, BufferGeometry, CanvasTexture, DoubleSide, LinearFilter, LinearMipmapLinearFilter, Matrix3, Mesh, PerspectiveCamera, Scene, ShaderMaterial, SRGBColorSpace, Vector4, WebGLRenderer } from "three";

export type Shot = HTMLImageElement | HTMLCanvasElement;
/** `top` e `bottom` com a frente para cima; `left` com a frente à esquerda; `right` com a frente à direita. Sem `right`, a forma repete a do lado fotografado e a cor vem da borda do topo. */
export interface Shots { top: Shot; left: Shot; right?: Shot; bottom?: Shot }
export interface Solid { turn(yaw: number, pitch: number): void; size(w: number, h: number): void; dispose(): void }

const N = 512;
interface Cut { canvas: HTMLCanvasElement; box: Vector4; lo: Float32Array; hi: Float32Array; ratio: number }

/** Mede a borda da peça ao longo do comprimento. A foto já chega recortada, só com o aparelho. */
function measure(img: Shot, along: "x" | "y", flip: boolean): Cut {
  const W = (img as HTMLImageElement).naturalWidth || img.width, H = (img as HTMLImageElement).naturalHeight || img.height;
  const canvas = document.createElement("canvas");
  canvas.width = W; canvas.height = H;
  const c = canvas.getContext("2d", { willReadFrequently: true })!;
  c.drawImage(img, 0, 0);
  const px = c.getImageData(0, 0, W, H), d = px.data;
  // Borda de cada linha ao longo do comprimento, na foto inteira.
  const len = along === "y" ? H : W, wide = along === "y" ? W : H;
  const a = new Int32Array(len).fill(wide), b = new Int32Array(len);
  for (let p = 0; p < W * H; p++) if (d[p * 4 + 3]! >= 128) { const x = p % W, y = (p / W) | 0, k = along === "y" ? y : x, m = along === "y" ? x : y; if (m < a[k]!) a[k] = m; if (m >= b[k]!) b[k] = m + 1; }
  const thick = (k: number) => Math.max(0, b[k]! - a[k]!), most = Math.max(...Array.from({ length: len }, (_, k) => thick(k)));
  let k0 = 0, k1 = len;
  while (k0 < len && !thick(k0)) k0++;
  while (k1 > k0 && !thick(k1 - 1)) k1--;
  // Cabo: trecho comprido e fino na ponta. O arredondado normal da peça é curto e fica.
  const thin = most * 0.2, least = (k1 - k0) * 0.04;
  let c0 = k0, c1 = k1;
  while (c0 < k1 && thick(c0) < thin) c0++;
  while (c1 > c0 && thick(c1 - 1) < thin) c1--;
  if (c0 - k0 > least) k0 = c0;
  if (k1 - c1 > least) k1 = c1;
  let m0 = wide, m1 = 0;
  for (let k = k0; k < k1; k++) if (thick(k)) { m0 = Math.min(m0, a[k]!); m1 = Math.max(m1, b[k]!); }
  const L = k1 - k0, lo = new Float32Array(N), hi = new Float32Array(N);
  for (let i = 0; i < N; i++) {
    const u = (i + 0.5) / N, k = k0 + Math.min(L - 1, Math.floor((flip ? 1 - u : u) * L));
    lo[i] = (a[k]! - m0) / L; hi[i] = (b[k]! - m0) / L;
  }
  const [x0, x1, y0, y1] = along === "y" ? [m0, m1, k0, k1] : [k0, k1, m0, m1];
  // Cor da borda espalhada para fora do recorte: a projeção nunca puxa pixel transparente.
  for (let p = 0; p < W * H; p++) if (d[p * 4 + 3]! < 128) d[p * 4 + 3] = 0;
  c.putImageData(px, 0, 0);
  const out = document.createElement("canvas");
  out.width = W; out.height = H;
  const o = out.getContext("2d")!;
  for (const r of [48, 24, 12, 6, 3, 1.5]) for (let a = 0; a < 16; a++) o.drawImage(canvas, Math.cos((a * Math.PI) / 8) * r, Math.sin((a * Math.PI) / 8) * r);
  o.drawImage(canvas, 0, 0);
  return { canvas: out, box: new Vector4(x0 / W, y0 / H, (x1 - x0) / W, (y1 - y0) / H), lo, hi, ratio: (along === "y" ? x1 - x0 : y1 - y0) / L };
}

const smooth = (a: Float32Array, r: number) => a.map((_, i) => { let s = 0, w = 0; for (let k = -r; k <= r; k++) { const j = Math.min(N - 1, Math.max(0, i + k)), g = Math.exp((-3 * k * k) / (r * r)); s += a[j]! * g; w += g; } return s / w; });
/**
 * Separa a roda do dorso. No perfil ela é um salto na metade da frente, e os dois pés do salto são
 * quinas para dentro: a ligação entre eles é o dorso, e o que passa dela é a roda.
 */
function spine(raw: Float32Array) {
  const a = smooth(raw, 5), out = raw.slice();
  const bend = (i: number) => a[Math.max(0, i - 11)]! + a[Math.min(N - 1, i + 11)]! - 2 * a[i]!;
  const foot = (from: number, to: number) => { let k = -1, m = 0.0012; for (let i = Math.max(12, from); i <= Math.min(N - 13, to); i++) if (bend(i) > m) { m = bend(i); k = i; } return k; };
  let best: [number, number] | null = null, top = 0.006;
  for (let i = 30; i < N * 0.42; i++) {
    if (bend(i) > -0.0015) continue;
    const l = foot(i - 75, i - 9), r = foot(i + 9, i + 75);
    if (l < 0 || r < 0) continue;
    const h = a[i]! - (a[l]! + ((a[r]! - a[l]!) * (i - l)) / (r - l));
    if (h > top) { top = h; best = [l, r]; }
  }
  if (!best) return out;
  const [l, r] = best, sl = (a[l]! - a[Math.max(0, l - 14)]!) / 14, sr = (a[Math.min(N - 1, r + 14)]! - a[r]!) / 14, w = r - l;
  // Curva que sai de um pé e chega no outro com a mesma inclinação do dorso vizinho.
  for (let i = l; i <= r; i++) { const t = (i - l) / w, u = 1 - t; out[i] = Math.min(raw[i]!, u * u * (1 + 2 * t) * a[l]! + t * t * (3 - 2 * t) * a[r]! + t * u * w * (u * sl - t * sr)); }
  return out;
}

const vert = `attribute float t; attribute float w; varying float wheel; varying vec3 p; varying vec3 n; varying vec3 e; varying float at; void main(){ p = position; n = normal; at = t; wheel = w; vec4 m = modelViewMatrix * vec4(position, 1.0); e = -m.xyz; gl_Position = projectionMatrix * m; }`;
const frag = `
varying vec3 p; varying vec3 n; varying vec3 e; varying float at; varying float wheel;
uniform sampler2D top, left, right, bottom; uniform vec4 bt, bl, br, bb; uniform float rt, rl, rr, rb, off; uniform bool under, both; uniform mat3 turn;
vec4 pick(sampler2D m, vec4 b, vec2 u){ return texture2D(m, vec2(b.x + clamp(u.x, 0.0, 1.0) * b.z, 1.0 - b.y - clamp(u.y, 0.0, 1.0) * b.w)); }
void main(){
  vec3 q = normalize(n);
  vec3 w = pow(abs(q), vec3(5.0));
  // Topo: x cruza a foto, z corre o comprimento. Lados: z corre o comprimento, y desce a foto.
  // Um respiro para dentro da borda evita o contorno claro que sobra do fundo da foto.
  float lz = 0.012 + at * 0.976;
  vec4 a = pick(top, bt, vec2(p.x * 0.965 / rt + 0.5, lz));
  vec4 l = pick(left, bl, vec2(lz, 0.5 + ((off - p.y) / rl - 0.5) * 0.965));
  vec4 r = both ? pick(right, br, vec2(1.0 - lz, 0.5 + ((off - p.y) / rr - 0.5) * 0.965)) : l;
  vec4 u = under ? pick(bottom, bb, vec2(0.5 - p.x / rb, at)) : vec4(vec3(0.03), 1.0);
  vec4 s = q.x < 0.0 ? l : r;
  vec4 v = q.y > 0.0 ? a : u;
  // Lado sem foto: frente e traseira espelham o outro lado; a lateral não, para não inventar botões.
  if (!both && q.x > 0.0) s.a *= smoothstep(0.35, 0.7, abs(q.z));
  float ws = (w.x * smoothstep(0.45, 0.8, abs(q.x)) + 0.25 * w.z) * s.a * (1.0 - wheel), wv = (w.y + 0.02) * v.a;
  vec3 c = (s.rgb * ws + v.rgb * wv) / max(ws + wv, 1e-4);
  vec3 vn = normalize((viewMatrix * vec4(turn * q, 0.0)).xyz);
  float key = dot(vn, normalize(vec3(-0.35, 0.8, 0.5)));
  float edge = pow(1.0 - max(dot(vn, normalize(e)), 0.0), 3.0);
  c = c * (0.86 + 0.2 * key) + edge * 0.10;
  gl_FragColor = vec4(c, 1.0);
}`;

export function solid(canvas: HTMLCanvasElement, shots: Shots): Solid {
  const top = measure(shots.top, "y", false), left = measure(shots.left, "x", false), right = shots.right ? measure(shots.right, "x", true) : null;
  const bottom = shots.bottom && measure(shots.bottom, "y", false);
  // Largura (de cima) e altura (média dos dois lados), tudo em fração do comprimento.
  const wl = smooth(top.lo, 3), wr = smooth(top.hi, 3), rl = left.ratio, rr = right?.ratio ?? rl, tall = Math.max(rl, rr);
  const roof = Float32Array.from({ length: N }, (_, i) => tall - Math.min(left.lo[i]! + tall - rl, (right ?? left).lo[i]! + tall - rr));
  const floor = smooth(Float32Array.from({ length: N }, (_, i) => tall - Math.max(left.hi[i]! + tall - rl, (right ?? left).hi[i]! + tall - rr)), 4);
  const back = smooth(spine(roof), 9), wheel = roof.map((v, i) => Math.max(0, v - back[i]! - 0.003));

  const A = 180, B = 144, pos = new Float32Array((A + 1) * (B + 1) * 3), along = new Float32Array((A + 1) * (B + 1)), hump = along.slice(), idx: number[] = [];
  const at = (a: Float32Array, u: number) => { const f = Math.min(N - 1, Math.max(0, u * N - 0.5)), i = Math.floor(f), j = Math.min(N - 1, i + 1); return a[i]! + (a[j]! - a[i]!) * (f - i); };
  const pw = (v: number, e: number) => Math.sign(v) * Math.abs(v) ** e;
  for (let i = 0; i <= A; i++) {
    // Mais anéis nas pontas, onde a forma fecha.
    const t = 0.5 - 0.5 * Math.cos((Math.PI * i) / A);
    const xl = at(wl, t) - top.ratio / 2, xr = at(wr, t) - top.ratio / 2, cap = Math.min(1, Math.sqrt(Math.min(t, 1 - t) / 0.018));
    const zb = at(floor, t), zt = at(back, t), mid = zb + (zt - zb) * 0.4, hw = ((xr - xl) / 2) * (i === 0 || i === A ? 0 : 1), cx = (xl + xr) / 2;
    for (let j = 0; j <= B; j++) {
      const a = (2 * Math.PI * j) / B, c = Math.cos(a), s = Math.sin(a), up = s >= 0, k = (i * (B + 1) + j) * 3;
      const x = cx + hw * pw(c, up ? 0.78 : 0.5);
      let y = mid + (up ? (zt - mid) * pw(s, 0.86) : (mid - zb) * pw(s, 0.5)) * cap;
      if (up) {
        const side = Math.max(0, 1 - (Math.abs(x) / (top.ratio * 0.062)) ** 6), h = at(wheel, t) * side;
        y += h;
        hump[i * (B + 1) + j] = Math.min(1, h * 200);
      }
      pos[k] = x; pos[k + 1] = y; pos[k + 2] = t - 0.5;
      along[i * (B + 1) + j] = t;
      if (i < A && j < B) { const q = i * (B + 1) + j; idx.push(q, q + 1, q + B + 1, q + 1, q + B + 2, q + B + 1); }
    }
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(pos, 3));
  g.setAttribute("t", new BufferAttribute(along, 1));
  g.setAttribute("w", new BufferAttribute(hump, 1));
  g.setIndex(idx);
  g.computeVertexNormals();
  // A costura do anel usa a mesma direção dos dois lados.
  const nm = g.getAttribute("normal");
  for (let i = 0; i <= A; i++) { const a = i * (B + 1), b = a + B; const x = nm.getX(a) + nm.getX(b), y = nm.getY(a) + nm.getY(b), z = nm.getZ(a) + nm.getZ(b), l = Math.hypot(x, y, z) || 1; nm.setXYZ(a, x / l, y / l, z / l); nm.setXYZ(b, x / l, y / l, z / l); }

  const gl = new WebGLRenderer({ canvas, alpha: true, antialias: true, powerPreference: "low-power" });
  const tex = (c: Cut) => { const t = new CanvasTexture(c.canvas); t.minFilter = LinearMipmapLinearFilter; t.magFilter = LinearFilter; t.anisotropy = gl.capabilities.getMaxAnisotropy(); return t; };
  const maps = [top, left, ...(right ? [right] : []), ...(bottom ? [bottom] : [])].map(tex), mr = right ? maps[2] : maps[1];
  const mat = new ShaderMaterial({
    vertexShader: vert, fragmentShader: frag, side: DoubleSide,
    uniforms: {
      top: { value: maps[0] }, left: { value: maps[1] }, right: { value: mr }, bottom: { value: bottom ? maps[maps.length - 1] : null }, both: { value: !!right }, under: { value: !!bottom },
      bt: { value: top.box }, bl: { value: left.box }, br: { value: (right ?? left).box }, bb: { value: bottom?.box ?? top.box },
      rt: { value: top.ratio }, rl: { value: rl }, rr: { value: rr }, rb: { value: bottom?.ratio ?? 1 }, off: { value: tall }, turn: { value: new Matrix3() },
    },
  });
  const mesh = new Mesh(g, mat);
  gl.outputColorSpace = SRGBColorSpace;
  const scene = new Scene(), cam = new PerspectiveCamera(24, 1, 0.1, 10);
  scene.add(mesh);
  const draw = () => gl.render(scene, cam);
  const lift = tall / 2;
  let yaw = 0, pitch = 0;
  const pose = () => {
    mesh.rotation.set(pitch, yaw, 0, "XYZ");
    mesh.position.set(0, -lift, 0).applyEuler(mesh.rotation);
    mesh.updateMatrixWorld();
    (mat.uniforms.turn!.value as Matrix3).setFromMatrix4(mesh.matrixWorld);
    draw();
  };
  cam.position.set(0, 0, 2.9);
  return {
    turn(y, p) { yaw = y; pitch = p; pose(); },
    size(w, h) { gl.setSize(w, h, false); cam.aspect = w / h; cam.updateProjectionMatrix(); pose(); },
    dispose() { for (const m of maps) m.dispose(); g.dispose(); mat.dispose(); gl.dispose(); gl.forceContextLoss(); },
  };
}
