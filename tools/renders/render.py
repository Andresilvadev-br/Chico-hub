"""Gera as imagens dos aparelhos (modelos originais, sem marca de terceiros).

uso: python render.py saida/ [tipo ...]   (requer `pip install bpy pillow numpy`)
Para cada tipo saem quatro arquivos: <tipo>-dark, -light, -spec (reflexos) e -mask, todos .webp.
A máscara marca as partes que recebem a cor escolhida pelo usuário.
"""
import math, os, sys, tempfile
import bpy, bmesh
import numpy as np
from mathutils import Vector
from PIL import Image

FONT = os.environ.get("CHICO_FONT", "/usr/share/fonts/opentype/inter/Inter-SemiBold.otf")
SIZE = int(os.environ.get("CHICO_SIZE", "960"))
SAMPLES = int(os.environ.get("CHICO_SAMPLES", "96"))
D = bpy.data


def srgb(h):
    c = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    return tuple(x / 12.92 if x <= .04045 else ((x + .055) / 1.055) ** 2.4 for x in c) + (1,)


def mat(name, color, rough=.45, metal=0., emit=0., coat=0., bump=0.):
    m = D.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = srgb(color)
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    b.inputs["Coat Weight"].default_value = coat
    b.inputs["Coat Roughness"].default_value = .06 if coat == 1 else .38
    if emit:
        b.inputs["Emission Color"].default_value = srgb(color)
        b.inputs["Emission Strength"].default_value = emit
    if bump:
        nt = m.node_tree
        n = nt.nodes.new("ShaderNodeTexNoise")
        n.inputs["Scale"].default_value = 900
        u = nt.nodes.new("ShaderNodeBump")
        u.inputs["Strength"].default_value = bump
        u.inputs["Distance"].default_value = .002
        nt.links.new(n.outputs[0], u.inputs["Height"])
        nt.links.new(u.outputs[0], b.inputs["Normal"])
    return m


class Mats:
    def __init__(s, light):
        s.body = mat("body", "#eceef1" if light else "#24272d", .42 if light else .5, coat=.12, bump=.06)
        s.body2 = mat("body2", "#dfe2e6" if light else "#1a1d22", .5, coat=.05, bump=.06)
        s.trim = mat("trim", "#9ea4ad" if light else "#0d0f12", .35)
        s.dark = mat("dark", "#15171b", .5)
        s.pad = mat("pad", "#1b1d22", .92, bump=.5)
        s.metal = mat("metal", "#d5d9e0" if light else "#8b929c", .24, 1.)
        s.accent = mat("accent", "#2f6bff", .35, coat=.4)
        s.glow = mat("glow", "#2f6bff", .4, emit=1.7 if light else 3)
        s.glass = mat("glass", "#05070a", .06, coat=1.)
        s.legend = mat("legend", "#4c525c" if light else "#c3c9d2", .6)
        s.tint = [s.body, s.body2]


def link(o, m=None):
    bpy.context.collection.objects.link(o)
    if m:
        o.data.materials.append(m)
    return o


def smooth(o):
    for p in o.data.polygons:
        p.use_smooth = True
    return o


def bevel(o, w, seg=5):
    b = o.modifiers.new("b", "BEVEL")
    b.width, b.segments, b.limit_method, b.harden_normals = w, seg, "ANGLE", False
    b.angle_limit = math.radians(35)
    return smooth(o)


def rbox(sx, sy, sz, r, m, at=(0, 0, 0), edge=.012, seg=10, taper=0., rot=(0, 0, 0)):
    """Prisma de cantos arredondados, com arestas suavizadas. `at` é o centro da base."""
    pts = []
    r = min(r, sx / 2 - 1e-4, sy / 2 - 1e-4)
    for cx, cy, a0 in ((sx / 2 - r, sy / 2 - r, 0), (-sx / 2 + r, sy / 2 - r, 90), (-sx / 2 + r, -sy / 2 + r, 180), (sx / 2 - r, -sy / 2 + r, 270)):
        for i in range(seg + 1):
            a = math.radians(a0 + 90 * i / seg)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    n = len(pts)
    kx, ky = 1 - 2 * taper / sx, 1 - 2 * taper / sy
    v = [(x, y, 0) for x, y in pts] + [(x * kx, y * ky, sz) for x, y in pts]
    f = [tuple(range(n - 1, -1, -1)), tuple(range(n, 2 * n))] + [(i, (i + 1) % n, n + (i + 1) % n, n + i) for i in range(n)]
    me = D.meshes.new("rbox")
    me.from_pydata(v, [], f)
    o = link(D.objects.new("rbox", me), m)
    o.location, o.rotation_euler = at, rot
    b = bevel(o, edge)
    o.modifiers["b"].angle_limit = math.radians(50)
    w = o.modifiers.new("w", "WEIGHTED_NORMAL")
    w.keep_sharp = False
    return b


def prim(kind, m, at, rot=(0, 0, 0), scale=(1, 1, 1), edge=0., **k):
    getattr(bpy.ops.mesh, f"primitive_{kind}_add")(location=at, rotation=rot, **k)
    o = bpy.context.object
    o.scale = scale
    o.data.materials.append(m)
    if edge:
        bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
        return bevel(o, edge)
    return smooth(o)


def cyl(r, h, m, at, rot=(0, 0, 0), edge=.01, v=96):
    return prim("cylinder", m, at, rot, edge=edge, radius=r, depth=h, vertices=v)


def torus(R, r, m, at, rot=(0, 0, 0), scale=(1, 1, 1)):
    return prim("torus", m, at, rot, scale, major_radius=R, minor_radius=r, major_segments=128, minor_segments=32)


def tube(pts, r, m, radii=None, flat=1.):
    c = D.curves.new("c", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution, c.resolution_u, c.use_fill_caps = "3D", r, 10, 24, True
    s = c.splines.new("NURBS")
    s.points.add(len(pts) - 1)
    for i, p in enumerate(pts):
        s.points[i].co = (*p, 1)
        s.points[i].radius = radii[i] if radii else 1
    s.use_endpoint_u, s.order_u = True, 4
    o = link(D.objects.new("t", c), m)
    if flat != 1:
        o.scale = (1, flat, 1)
    return o


def text(s, size, m, at, rot=(0, 0, 0)):
    c = D.curves.new("tx", "FONT")
    c.body, c.size, c.align_x, c.align_y, c.extrude = s, size, "CENTER", "CENTER", .0004
    c.font = D.fonts.load(FONT, check_existing=True)
    o = link(D.objects.new("tx", c), m)
    o.location, o.rotation_euler = at, rot
    return o


def field(outline, height, groove, mats, assign, nr=260, na=900, skirt=.18, z0=0.):
    """Casco em coordenadas polares: contorno r(θ), altura z(x, y, ρ) e sulcos por distância."""
    th = np.linspace(0, 2 * np.pi, na, endpoint=False)
    rho = np.linspace(0, 1, nr)[1:]
    ox, oy = outline(th)
    X, Y = ox[None] * rho[:, None], oy[None] * rho[:, None]
    Z = height(X, Y, rho[:, None] * np.ones_like(X))
    g = groove(X, Y) if groove else np.zeros_like(X)
    Z = np.maximum(Z - g, 0) + z0
    v = np.concatenate([[[0, 0, float(height(np.zeros(1), np.zeros(1), np.zeros(1))[0]) + z0]], np.stack([X, Y, Z], -1).reshape(-1, 3)])
    n = nr - 1
    faces = [(0, 1 + j, 1 + (j + 1) % na) for j in range(na)]
    i, j = np.meshgrid(np.arange(n - 1), np.arange(na), indexing="ij")
    a, b = 1 + i * na + j, 1 + i * na + (j + 1) % na
    q = np.stack([a, a + na, b + na, b], -1).reshape(-1, 4)
    faces += q.tolist()
    me = D.meshes.new("field")
    me.from_pydata(v.tolist(), [], faces)
    o = link(D.objects.new("field", me))
    for m in mats:
        me.materials.append(m)
    cx = v[:, :2][q].mean(1)
    idx = np.zeros(len(faces), int)
    idx[na:] = assign(cx[:, 0], cx[:, 1])
    me.polygons.foreach_set("material_index", idx)
    return smooth(o)


def seg_dist(X, Y, pts):
    d = np.full(X.shape, 9.)
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        dx, dy = x1 - x0, y1 - y0
        t = np.clip(((X - x0) * dx + (Y - y0) * dy) / (dx * dx + dy * dy), 0, 1)
        d = np.minimum(d, np.hypot(X - x0 - t * dx, Y - y0 - t * dy))
    return d


# ---------------------------------------------------------------- aparelhos

def loft(point, nu, nv, disp, mats, assign, cap=True):
    """Superfície P(u, v) fechada nas pontas de v; `disp` desloca ao longo da normal."""
    u = np.linspace(0, 1, nu)
    v = np.linspace(0, 1, nv)
    U, V = np.meshgrid(u, v, indexing="ij")
    P = point(U, V)
    du = np.gradient(P, axis=0)
    dv = np.gradient(P, axis=1)
    N = np.cross(dv, du)
    N /= np.linalg.norm(N, axis=-1, keepdims=True) + 1e-9
    mid = N[nu // 2, nv // 2]
    if mid[2] < 0:
        N = -N
    P2 = P + N * disp(P, N)[..., None]
    i, j = np.meshgrid(np.arange(nu - 1), np.arange(nv - 1), indexing="ij")
    a = i * nv + j
    f = np.stack([a, a + nv, a + nv + 1, a + 1], -1).reshape(-1, 4)
    me = D.meshes.new("loft")
    me.from_pydata(P2.reshape(-1, 3).tolist(), [], f.tolist())
    o = link(D.objects.new("loft", me))
    for m in mats:
        me.materials.append(m)
    c = P.reshape(-1, 3)[f].mean(1)
    n = N.reshape(-1, 3)[f].mean(1)
    me.polygons.foreach_set("material_index", assign(c, n).astype(int))
    bm = bmesh.new()
    bm.from_mesh(me)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(me)
    bm.free()
    return smooth(o)


def line_groove(d, w, depth):
    return -depth * np.exp(-(d / w) ** 4)


def mouse(M):
    # Proporções de um mouse simétrico leve: 125 × 63 × 40 mm (1 un. = 62,5 mm).
    Y = np.array([-1, -.92, -.75, -.5, -.2, .1, .4, .7, .88, 1.])
    HW = np.array([.0, .27, .425, .50, .488, .462, .465, .49, .47, .40])
    HH = np.array([.10, .30, .485, .615, .655, .60, .50, .385, .30, .235])
    def sp(xs, ys):  # Catmull-Rom monotônico o bastante para um casco
        m = np.gradient(ys, xs)
        def f(x):
            i = np.clip(np.searchsorted(xs, x) - 1, 0, len(xs) - 2)
            h = xs[i + 1] - xs[i]
            t = (x - xs[i]) / h
            return (2 * t**3 - 3 * t**2 + 1) * ys[i] + (t**3 - 2 * t**2 + t) * h * m[i] + (-2 * t**3 + 3 * t**2) * ys[i + 1] + (t**3 - t**2) * h * m[i + 1]
        return f
    fw, fh = sp(Y, HW), sp(Y, HH)
    def point(U, V):
        # v concentra amostras nas pontas arredondadas.
        s = -np.cos(np.pi * V)
        y = s
        r_back = np.sqrt(np.clip(1 - np.clip((-y - .55) / .45, 0, 1) ** 2.2, 0, 1))
        r_front = np.clip(1 - np.clip((y - .90) / .10, 0, 1) ** 2.6, 0, 1) ** .42
        w = np.maximum(np.interp(y, Y, HW), fw(y)) * 1
        w = np.where(y < -.55, fw(-.55) * r_back, w) * r_front
        h = np.where(y < -.55, .10 + (fh(-.55) - .10) * r_back ** 1.15, fh(y)) * (.35 + .65 * r_front)
        a = np.pi * (1.18 * U - .09)  # passa um pouco da vertical para fechar embaixo
        c, sn = -np.cos(a), np.sin(a)
        n = 2.45
        x = np.sign(c) * np.abs(c) ** (2 / n)
        z = np.sign(sn) * np.abs(sn) ** (2 / n)
        zb = .20
        waist = 1 - .11 * np.exp(-((y - .12) / .42) ** 2) * np.clip(1 - np.maximum(z, 0) * 1.7, 0, 1)
        X = x * w * waist * np.where(z < 0, 1 + z * .5, 1)
        Z = zb + np.where(z >= 0, z * (h - zb).clip(.03), z * .42)
        return np.stack([X, y * 1.0, np.maximum(Z, 0)], -1)
    # Região dos botões laterais, em (y, z) sobre a parede esquerda.
    def side(P):
        y, z = P[..., 1], P[..., 2]
        top = .385 - .05 * (y - .1) ** 2
        cy = np.abs(y - .05) - .36
        cz = np.abs(z - (top - .055)) - .052
        q = np.hypot(np.maximum(cy + .045, 0), np.maximum(cz + .045, 0)) + np.minimum(np.maximum(cy, cz) + .045, 0) - .045
        return np.where(P[..., 0] < -.2, q, 9.)
    def seam(P):  # linha entre a casca superior e a base
        y, z = P[..., 1], P[..., 2]
        return z - (.215 + .05 * np.clip(y, -1, 1) ** 2 * (y < 0) - .03 * y)
    def back(P):  # junção entre botões e apoio da palma
        return P[..., 1] - (-.02 + .10 * np.abs(P[..., 0] / .47) ** 2.2)
    def slot(P):
        x, y = P[..., 0], P[..., 1]
        return np.hypot(np.maximum(np.abs(x) - .028, 0), np.maximum(np.abs(y - .56) - .19, 0)) - .038
    def disp(P, N):
        x, y, z = P[..., 0], P[..., 1], P[..., 2]
        topside = N[..., 2] > .12
        s = side(P)
        d = np.zeros_like(x)
        up = z > .27
        sm = np.abs(seam(P))
        d += line_groove(np.where(z < .5, sm, 9), .0075, .022)
        b = back(P)
        d += line_groove(np.where(up & (seam(P) > .02) & (s > .012), np.abs(b), 9), .0068, .03)
        d += line_groove(np.where((b > 0) & (z > .15), np.abs(x), 9), .0075, .035)
        d += .016 / (1 + np.exp(np.clip(s / .006, -40, 40)))
        d += line_groove(np.abs(s - .006), .0062, .034)
        d += line_groove(np.where(s < .01, np.abs(y - .05), 9), .0062, .03)
        q = slot(P)
        d -= np.where(topside, .22 / (1 + np.exp(np.clip(q / .0035, -40, 40))), 0)
        return d
    def assign(c, n):
        q = slot(c)
        s = side(c)
        return np.where((q < .004) & (n[:, 2] > .1), 2, np.where(s < 0, 1, np.where(seam(c) < 0, 1, 0)))
    loft(point, 1300, 1700, disp, [M.body, M.body2, M.dark], assign)
    # Roda de borracha estriada.
    zc = float(.40)
    ax = (0, math.pi / 2, 0)
    cyl(.158, .062, M.pad, (0, .56, zc), ax, .02)
    for i in range(44):
        a = i / 44 * 2 * math.pi
        rbox(.052, .0085, .010, .003, M.pad, (0, .56 + .155 * math.cos(a), zc + .155 * math.sin(a)), .0025, 3, rot=(a - math.pi / 2, 0, 0))
    for s in (-1, 1):
        cyl(.150, .006, M.metal, (s * .0325, .56, zc), ax, .002)
    # Botão de DPI e LED de estado.
    z = float(fh(.22)) - .004
    rbox(.052, .12, .018, .025, M.body2, (0, .235, z - .006), .006, rot=(-.32, 0, 0))
    rbox(.020, .020, .010, .009, M.glow, (0, .10, float(fh(.10)) - .004), .003, rot=(-.2, 0, 0))
    return dict(cam=(-1.75, -2.35, 3.9), look=(0, -.02, .22), scale=2.12, aspect=(.86, 1))


ROWS_60 = [
    [("Esc", 1)] + [(c, 1) for c in "1234567890-="] + [("⌫", 2)],
    [("Tab", 1.5)] + [(c, 1) for c in "QWERTYUIOP´["] + [("⏎", 1.5)],
    [("Caps", 1.75)] + [(c, 1) for c in "ASDFGHJKLÇ~"] + [("]", 1), ("", 1.25)],
    [("Shift", 1.25), ("\\", 1)] + [(c, 1) for c in "ZXCVBNM,.;/"] + [("Shift", 1.75)],
    [("Ctrl", 1.25), ("Win", 1.25), ("Alt", 1.25), ("", 6.25), ("AltGr", 1.25), ("Fn", 1.25), ("Menu", 1.25), ("Ctrl", 1.25)],
]


def keyboard(M, layout="60"):
    U = .19
    rows = []  # (x, y, w, legenda)
    def put(x, y, seq):
        for c, w in seq:
            rows.append((x, y, w, c))
            x += w
    top = 0
    if layout != "60":
        for x, seq in ((0, ["Esc"]), (2, ["F1", "F2", "F3", "F4"]), (6.5, ["F5", "F6", "F7", "F8"]), (11, ["F9", "F10", "F11", "F12"]), (15.25, ["PrtSc", "Scr", "Pause"])):
            put(x, 0, [(s, 1) for s in seq])
        top = 1.35
        put(15.25, top, [("Ins", 1), ("Home", 1), ("PgUp", 1)])
        put(15.25, top + 1, [("Del", 1), ("End", 1), ("PgDn", 1)])
        put(16.25, top + 3, [("↑", 1)])
        put(15.25, top + 4, [("←", 1), ("↓", 1), ("→", 1)])
    for i, r in enumerate(ROWS_60):
        if i == 0 and layout != "60":
            r = [("'", 1)] + r[1:]
        put(0, top + i, r)
    if layout == "full":
        for i, s in enumerate((["Num", "/", "*", "-"], ["7", "8", "9"], ["4", "5", "6"], ["1", "2", "3"])):
            put(18.5, top + i, [(c, 1) for c in s])
        put(18.5, top + 4, [("0", 2), (",", 1)])
        tall = [(21.5, top + 1, "+"), (21.5, top + 3, "⏎")]
    else:
        tall = []
    W = max(x + w for x, _, w, _ in rows)
    H = top + 5
    if layout == "full":
        W = 22.5
    ox, oy = -W * U / 2, H * U / 2
    m = .075
    rbox(W * U + 2 * m, H * U + 2 * m, .13, .07, M.body2, (0, 0, -.12), .022)
    rbox(W * U + .03, H * U + .03, .02, .03, M.dark, (0, 0, -.005), .004)
    rbox(W * U + 2 * m - .05, .012, .012, .005, M.glow, (0, -H * U / 2 - m - .002, -.085), .003)
    def key(x, y, w, h, c):
        sx, sy = w * U - .014, h * U - .014
        px, py = ox + (x + w / 2) * U, oy - (y + h / 2) * U
        esc = c == "Esc"
        rbox(sx, sy, .085, .026, M.accent if esc else M.body, (px, py, .012), .012, 5, taper=.018)
        if c:
            s = .066 if len(c) == 1 else .040 if len(c) < 5 else .034
            text(c, s, M.legend if not esc else mat_white(), (px - (0 if len(c) == 1 else 0), py + .008, .0976))
    for x, y, w, c in rows:
        key(x, y, w, 1, c)
    for x, y, c in tall:
        key(x, y, 1, 2, c)
    w = W * U + 2 * m
    return dict(cam=(0, -1.5, 6), look=(0, 0, 0), scale=w * 1.05, aspect=(1, (H * U + 2 * m + .10) / w), size=1.5)


def mat_white():
    return D.materials.get("lw") or mat("lw", "#ffffff", .5)


def headset(M, mic=True):
    # Arco: suporte metálico, capa e almofada, no plano XZ.
    def arc(R, z, a0=8, n=17, sx=1.):
        return [(sx * R * math.cos(math.radians(a0 + (180 - 2 * a0) * i / (n - 1))), 0, z + 1.12 * R * math.sin(math.radians(a0 + (180 - 2 * a0) * i / (n - 1)))) for i in range(n)]
    o = tube(arc(.80, .28), .062, M.body, flat=2.6)
    o = tube(arc(.725, .26, 32), .062, M.pad, flat=2.4)
    for s in (-1, 1):
        # Haste e garfo.
        rbox(.05, .17, .42, .02, M.metal, (s * .795, 0, .06), .012, rot=(0, s * -.03, 0))
        rbox(.085, .24, .16, .035, M.body2, (s * .80, 0, .36), .02)
        tube([(s * .82, -.36, -.22), (s * .85, -.35, -.02), (s * .845, -.18, .12), (s * .83, 0, .155), (s * .845, .18, .12), (s * .85, .35, -.02), (s * .82, .36, -.22)], .034, M.metal)
        for y in (-.355, .355):
            cyl(.05, .06, M.trim, (s * .82, y, -.22), (math.pi / 2, 0, 0), .012)
        # Concha.
        ry = (0, math.pi / 2, 0)
        prim("uv_sphere", M.body, (s * .80, 0, -.22), (0, 0, 0), (.15, .325, .40), segments=128, ring_count=64, radius=1)
        cy = cyl(1, .14, M.body2, (s * .735, 0, -.22), ry, 0)
        cy.scale = (.405, .33, 1)
        torus(.275, .098, M.pad, (s * .635, 0, -.22), ry, (1.13, .86, 1.0))
        d = cyl(1, .012, M.dark, (s * .575, 0, -.22), ry, 0)
        d.scale = (.26, .19, 1)
        p = cyl(.19, .05, M.trim, (s * .955, 0, -.22), ry, .015)
        cyl(.155, .056, M.metal, (s * .957, 0, -.22), ry, .02)
        torus(.172, .007, M.glow, (s * .981, 0, -.22), ry)
    if mic:
        tube([(-.80, -.22, -.44), (-.80, -.42, -.56), (-.74, -.66, -.66), (-.58, -.86, -.70), (-.42, -.93, -.70)], .021, M.dark)
        prim("uv_sphere", M.pad, (-.36, -.95, -.70), (0, 0, .25), (.115, .062, .062), segments=64, ring_count=32, radius=1)
        cyl(.05, .06, M.trim, (-.80, -.2, -.43), (math.pi / 2 + .4, 0, 0), .012)
    return dict(cam=(2.9, -4.6, 1.5), look=(0, -.1, .13), scale=2.32, aspect=(1, 1))


def microphone(M):
    cyl(.60, .07, M.body2, (0, 0, .035), edge=.03)
    cyl(.545, .012, M.trim, (0, 0, .074), edge=.004)
    tube([(0, .06, .05), (0, .16, .42), (0, .22, .8), (0, .16, 1.02), (0, .10, 1.10)], .045, M.metal)
    for s in (-1, 1):
        tube([(0, .1, 1.10), (s * .2, .1, 1.10), (s * .39, .06, 1.16), (s * .41, 0, 1.36), (s * .41, 0, 1.52)], .03, M.metal)
        cyl(.075, .07, M.trim, (s * .395, 0, 1.52), (0, math.pi / 2, 0), .015)
    cyl(.355, .72, M.body, (0, 0, 1.55), edge=.06)
    cyl(.36, .035, M.trim, (0, 0, 1.915), edge=.012)
    torus(.336, .02, M.glow, (0, 0, 1.196))
    # Grade: núcleo escuro e malha metálica.
    cyl(.315, .5, M.dark, (0, 0, 2.16), edge=.14)
    bpy.ops.mesh.primitive_uv_sphere_add(segments=72, ring_count=54, radius=1, location=(0, 0, 2.12))
    g = bpy.context.object
    for v in g.data.vertices:  # cápsula: superelipse vertical
        x, y, z = v.co
        r = math.hypot(x, y)
        k = (abs(z) ** 3 + r ** 3) ** (1 / 3) or 1
        v.co = (x / k * .345, y / k * .345, z / k * .43)
    g.data.materials.append(M.metal)
    w = g.modifiers.new("w", "WIREFRAME")
    w.thickness = .0095
    cyl(.052, .05, M.trim, (0, -.352, 1.44), (math.pi / 2, 0, 0), .012)
    torus(.062, .006, M.glow, (0, -.362, 1.44), (math.pi / 2, 0, 0))
    return dict(cam=(1.3, -5.6, 2.6), look=(0, 0, 1.23), scale=2.95, aspect=(.6, 1))


def controller(M):
    def outline(th):
        c, s = np.cos(th), np.sin(th)
        x = 1.0 * np.sign(c) * np.abs(c) ** .82
        y = .56 * np.sign(s) * np.abs(s) ** .8
        # Empunhaduras: puxa os cantos inferiores para baixo e abre levemente.
        k = np.exp(-((np.abs(x) - .78) / .23) ** 2) * (s < .25) * np.clip((.25 - s) / 1., 0, 1)
        dip = np.exp(-(x / .42) ** 4) * (s < 0) * -s
        return x * (1 + .06 * k), y - .62 * k + .10 * dip
    def height(X, Y, R):
        base = .30 + .06 * np.exp(-((np.abs(X) - .72) / .3) ** 2)
        return base * (1 - np.clip(R, 0, 1) ** 3.6) ** .55 + .02
    def groove(X, Y):
        g = .02 * np.exp(-(seg_dist(X, Y, [(-.34, .6), (-.30, .16), (-.18, .05), (.18, .05), (.30, .16), (.34, .6)]) / .009) ** 4)
        for x, y, r in ((-.60, .20, .185), (.31, -.17, .185), (-.31, -.17, .17), (.62, .17, .225)):
            d = np.hypot(X - x, Y - y)
            g = np.maximum(g, .032 * np.exp(-((d - r) / .012) ** 4))
        return g
    field(outline, height, groove, [M.body, M.dark], lambda x, y: np.zeros_like(x, int), nr=420, na=1400)
    for x, y in ((-.60, .20), (.31, -.17)):
        cyl(.155, .03, M.dark, (x, y, .345), edge=.01)
        cyl(.075, .14, M.dark, (x, y, .40), edge=.01)
        cyl(.135, .05, M.dark, (x, y, .475), edge=.02)
        torus(.115, .016, M.trim, (x, y, .50))
    for a in (0, math.pi / 2):
        rbox(.27, .09, .06, .02, M.trim, (-.31, -.17, .33), .014, rot=(0, 0, a))
    for i in range(4):
        a = i * math.pi / 2
        m = M.accent if i == 3 else M.trim
        cyl(.062, .07, m, (.62 + .125 * math.cos(a), .17 + .125 * math.sin(a), .37), edge=.022)
    cyl(.062, .03, M.metal, (0, .30, .335), edge=.01)
    torus(.072, .007, M.glow, (0, .30, .342))
    for s in (-1, 1):
        rbox(.075, .036, .03, .017, M.trim, (s * .16, .155, .312), .006)
        rbox(.44, .15, .13, .06, M.body2, (s * .60, .475, .09), .04, rot=(.12, 0, -s * .16))
    return dict(cam=(0, -1.7, 5), look=(0, -.20, .12), scale=2.42, aspect=(1, .80))


def webcam(M):
    rbox(1.7, .52, .44, .25, M.body, (0, .22, .8), .08, rot=(math.pi / 2, 0, 0))
    rbox(1.60, .43, .03, .21, M.glass, (0, -.205, .8), .012, rot=(math.pi / 2, 0, 0))
    cyl(.185, .07, M.dark, (0, -.25, .8), (math.pi / 2, 0, 0), .02)
    torus(.178, .014, M.metal, (0, -.282, .8), (math.pi / 2, 0, 0))
    prim("uv_sphere", M.glass, (0, -.22, .8), (0, 0, 0), (.13, .09, .13), segments=64, ring_count=32, radius=1)
    torus(.085, .006, M.trim, (0, -.30, .8), (math.pi / 2, 0, 0))
    cyl(.018, .02, M.glow, (.42, -.235, .8), (math.pi / 2, 0, 0), .004)
    for x in (-.45, -.51, -.57):
        cyl(.012, .02, M.trim, (x, -.235, .8), (math.pi / 2, 0, 0), .003)
    cyl(.07, .24, M.metal, (0, .05, .46), edge=.01)
    rbox(.62, .56, .09, .06, M.body2, (0, .02, .27), .03)
    rbox(.62, .08, .36, .035, M.body2, (0, .27, -.02), .03, rot=(-.16, 0, 0))
    rbox(.62, .06, .13, .025, M.body2, (0, -.24, .17), .02)
    return dict(cam=(1.7, -5, 1.7), look=(0, 0, .5), scale=2.0, aspect=(1, .72))


def monitor(M):
    cyl(.0001, .0001, M.dark, (0, 0, 0), edge=0)
    rbox(3.2, 1.86, .10, .05, M.body2, (0, .05, 1.52), .025, rot=(math.pi / 2, 0, 0))
    s = rbox(3.12, 1.76, .012, .025, M.glass, (0, -.05, 1.53), .003, rot=(math.pi / 2, 0, 0))
    m = D.materials.new("screen")
    m.use_nodes = True
    nt = m.node_tree
    b = nt.nodes["Principled BSDF"]
    tc, sep, ramp, mix = nt.nodes.new("ShaderNodeTexCoord"), nt.nodes.new("ShaderNodeSeparateXYZ"), nt.nodes.new("ShaderNodeValToRGB"), nt.nodes.new("ShaderNodeMath")
    wave = nt.nodes.new("ShaderNodeTexWave")
    wave.inputs["Scale"].default_value = .35
    wave.inputs["Distortion"].default_value = 5
    wave.inputs["Detail"].default_value = 1
    nt.links.new(tc.outputs["Object"], wave.inputs["Vector"])
    ramp.color_ramp.elements[0].color = srgb("#070a12")
    ramp.color_ramp.elements[1].color = srgb("#2f6bff")
    e = ramp.color_ramp.elements.new(.6)
    e.color = srgb("#0e2460")
    nt.links.new(wave.outputs["Fac"], ramp.inputs[0])
    nt.links.new(ramp.outputs[0], b.inputs["Emission Color"])
    b.inputs["Emission Strength"].default_value = .75
    b.inputs["Base Color"].default_value = (0, 0, 0, 1)
    b.inputs["Roughness"].default_value = .25
    s.data.materials[0] = m
    rbox(.30, .10, 1.0, .04, M.body, (0, .16, .06), .02)
    rbox(1.15, .62, .045, .06, M.body, (0, .10, 0), .018)
    return dict(cam=(1.1, -7, 1.9), look=(0, 0, 1.2), scale=3.5, aspect=(1, .78))


def mousepad(M):
    rbox(2.3, 1.75, .05, .12, M.glow, (0, 0, -.02), .02)
    rbox(2.26, 1.71, .05, .10, M.pad, (0, 0, .0), .015)
    for i in range(5):
        rbox(.012, .34, .002, .004, M.metal, (.66 + i * .07, -.60, .0501), .0005, 3, rot=(0, 0, -.5))
    return dict(cam=(0, -3.2, 5), look=(0, 0, 0), scale=2.5, aspect=(1, .72))


def receiver(M):
    rbox(.62, .44, .20, .09, M.body, (0, -.27, 0), .05)
    cyl(.055, .02, M.trim, (0, -.30, .20), edge=.004)
    torus(.06, .006, M.glow, (0, -.30, .207))
    rbox(.50, .52, .17, .012, M.metal, (0, .20, .015), .008)
    for s in (-1, 1):
        rbox(.085, .10, .004, .006, M.dark, (s * .11, .25, .184), .001)
    rbox(.44, .02, .10, .004, M.dark, (0, .455, .05), .002)
    return dict(cam=(1.7, -3.3, 3.0), look=(0, 0, .08), scale=1.32, aspect=(1, .9))


def audio_interface(M):
    rbox(2.0, 1.15, .62, .10, M.body, (0, 0, .05), .05)
    rbox(1.88, .52, .02, .06, M.dark, (0, -.572, .36), .008, rot=(math.pi / 2, 0, 0))
    def knob(x, y, z, r, rot):
        cyl(r, .10, M.trim, (x, y, z), rot, .018)
        torus(r * 1.16, .008, M.glow, (x, y + (.03 if rot[0] else 0), z), rot)
    f = (math.pi / 2, 0, 0)
    for x in (-.68, -.24):
        cyl(.135, .05, M.metal, (x, -.60, .36), f, .012)
        cyl(.10, .06, M.dark, (x, -.602, .36), f, .01)
        for a in (90, 210, 330):
            cyl(.02, .065, M.metal, (x + .052 * math.cos(math.radians(a)), -.604, .36 + .052 * math.sin(math.radians(a))), f, .002)
    knob(.20, -.64, .36, .085, f)
    knob(.62, -.64, .36, .15, f)
    rbox(.02, .11, .012, .006, mat_white(), (.62, -.692, .43), .002, rot=(math.pi / 2, 0, 0))
    for x in (-.8, .8):
        rbox(.22, .9, .05, .04, M.dark, (x, 0, 0), .01)
    return dict(cam=(1.9, -5, 2.3), look=(0, 0, .33), scale=2.45, aspect=(1, .62))


def other(M):
    rbox(.52, .85, .25, .10, M.body, (0, -.2, 0), .06)
    rbox(.36, .40, .125, .062, M.metal, (0, .40, .062), .012, seg=12)
    rbox(.30, .01, .075, .036, M.dark, (0, .604, .087), .002)
    tube([(0, -.60, .125), (0, -.9, .125), (.05, -1.15, .10), (.30, -1.30, .06), (.62, -1.25, .05), (.8, -1.0, .05)], .062, M.trim)
    torus(.05, .006, M.glow, (0, -.3, .25))
    return dict(cam=(1.4, -3.4, 3.6), look=(.13, -.35, .08), scale=2.1, aspect=(1, 1))


KINDS = {
    "mouse": mouse,
    "keyboard_60": lambda M: keyboard(M, "60"),
    "keyboard_tkl": lambda M: keyboard(M, "tkl"),
    "keyboard_full": lambda M: keyboard(M, "full"),
    "headset": headset,
    "headphones": lambda M: headset(M, False),
    "microphone": microphone,
    "controller": controller,
    "webcam": webcam,
    "monitor": monitor,
    "mousepad": mousepad,
    "receiver": receiver,
    "audio_interface": audio_interface,
    "other": other,
}


def area(name, at, look, size, power, color="#ffffff"):
    l = D.lights.new(name, "AREA")
    l.energy, l.size, l.color = power, size, srgb(color)[:3]
    o = D.objects.new(name, l)
    bpy.context.collection.objects.link(o)
    o.location = at
    o.rotation_euler = (Vector(look) - Vector(at)).to_track_quat("-Z", "Y").to_euler()


def scene(kind, light):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    M = Mats(light)
    c = KINDS[kind](M)
    sc = bpy.context.scene
    look, cam, s = Vector(c["look"]), Vector(c["cam"]), c["scale"]
    cd = D.cameras.new("cam")
    co = D.objects.new("cam", cd)
    sc.collection.objects.link(co)
    sc.camera = co
    d = (cam - look).normalized() * s * 3.4
    co.location = look + d
    co.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler()
    cd.lens = 85
    ax, ay = c["aspect"]
    cd.sensor_width = 85 * s / (s * 3.4) * 1.0 * max(ax, ay) if ax >= ay else 85 / 3.4 * 1.0
    cd.sensor_fit = "AUTO"
    k = SIZE * c.get("size", 1)
    sc.render.resolution_x, sc.render.resolution_y = round(k * ax), round(k * ay)
    q = s * s
    f = lambda x, y, z: tuple(look + Vector((x, y, z)) * s)
    p = 36 if light else 84
    area("key", f(-1.5, -.9, 2.3), look, 1.5 * s, p * q)
    area("fill", f(1.9, -1.4, 1.1), look, 1.8 * s, p * .33 * q, "#dfe8ff")
    area("rim", f(1.3, 1.9, 1.2), look, .9 * s, p * .9 * q, "#cfdcff")
    area("rim2", f(-1.7, 1.5, .5), look, .7 * s, p * .5 * q)
    w = D.worlds.new("w")
    sc.world = w
    w.use_nodes = True
    w.node_tree.nodes["Background"].inputs[0].default_value = srgb("#aab4c4")
    w.node_tree.nodes["Background"].inputs[1].default_value = .22 if light else .35
    sc.render.engine = "CYCLES"
    sc.cycles.samples = SAMPLES
    sc.cycles.use_denoising = True
    sc.cycles.max_bounces = 6
    sc.render.film_transparent = True
    sc.view_settings.view_transform = "AgX" if not light else "Standard"
    sc.render.image_settings.file_format = "PNG"
    sc.render.image_settings.color_mode = "RGBA"
    return M


def shot(path):
    bpy.context.scene.render.filepath = path
    bpy.ops.render.render(write_still=True)
    return Image.open(path).convert("RGBA")


def main(out, kinds):
    os.makedirs(out, exist_ok=True)
    tmp = tempfile.mkdtemp()
    for k in kinds:
        for light in (False, True):
            M = scene(k, light)
            im = shot(f"{tmp}/{k}.png")
            im.save(f"{out}/{k}-{'light' if light else 'dark'}.webp", quality=88, method=6)
        # Reflexos isolados: devolvem o brilho à versão colorida.
        for m in list(D.materials):
            b = m.node_tree.nodes.get("Principled BSDF")
            if not b:
                continue
            for l in list(b.inputs["Base Color"].links) + list(b.inputs["Emission Color"].links):
                m.node_tree.links.remove(l)
            b.inputs["Base Color"].default_value = (0, 0, 0, 1)
            b.inputs["Emission Strength"].default_value = 0
            if m not in M.tint:
                b.inputs["Specular IOR Level"].default_value = 0
                b.inputs["Metallic"].default_value = 0
                b.inputs["Coat Weight"].default_value = 0
        sp = shot(f"{tmp}/s.png")
        Image.alpha_composite(Image.new("RGBA", sp.size, (0, 0, 0, 255)), sp).convert("RGB").save(f"{out}/{k}-spec.webp", quality=80, method=6)
        # Máscara: partes tingíveis emitem branco; o resto, preto.
        for m in list(D.materials):
            on = m in M.tint
            nt = m.node_tree
            nt.nodes.clear()
            e, o = nt.nodes.new("ShaderNodeEmission"), nt.nodes.new("ShaderNodeOutputMaterial")
            e.inputs[0].default_value = (1, 1, 1, 1) if on else (0, 0, 0, 1)
            nt.links.new(e.outputs[0], o.inputs[0])
        sc = bpy.context.scene
        sc.cycles.samples, sc.cycles.use_denoising, sc.cycles.max_bounces = 24, False, 0
        sc.view_settings.view_transform = "Raw"
        r, _, _, a = shot(f"{tmp}/m.png").split()
        mask = Image.composite(r, Image.new("L", r.size, 0), a)
        Image.merge("RGBA", [Image.new("L", r.size, 255)] * 3 + [mask]).save(f"{out}/{k}-mask.webp", quality=80, method=6)
        print("ok", k, r.size, flush=True)


if __name__ == "__main__":
    a = sys.argv[1:]
    main(a[0], a[1:] or list(KINDS))
