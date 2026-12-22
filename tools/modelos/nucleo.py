"""Núcleo da modelagem procedural (Blender/bpy, só CPU).

A ideia: o corpo do aparelho é uma superfície matemática calibrada pelas medidas
oficiais (`campo(P) < 0` dentro). Cada peça – casco, botão, base… – é um recorte
dessa superfície: um sólido fechado, com espessura, borda arredondada e folga até
a peça vizinha. Por isso cada uma continua separada para clicar, colorir e animar.

Unidade: milímetro. x = direita de quem usa, y = da frente (0) para trás, z = altura.
Esse trio é canhoto; `objeto` espelha x ao gravar, para o Blender receber o real.
"""
import math
import bpy
import numpy as np
from mathutils.geometry import delaunay_2d_cdt
from scipy.interpolate import PchipInterpolator, CubicSpline
from scipy.spatial import cKDTree
from shapely import contains_xy, prepare
from shapely.geometry import Polygon

ESC = 0.1  # 1 unidade do Blender = 1 cm


# ───────────── curvas ─────────────
def curva(pares):
    a = np.array(pares, float)
    f = PchipInterpolator(a[:, 0], a[:, 1])
    lo, hi = a[0, 0], a[-1, 0]
    return lambda v: f(np.clip(v, lo, hi))


def polar(pares):
    """Raio por ângulo (graus, 0 = frente), fechado e suave."""
    a = np.array(sorted(pares), float)
    a = np.vstack([a, [a[0, 0] + 360, a[0, 1]]])
    f = CubicSpline(a[:, 0], a[:, 1], bc_type='periodic')
    return lambda g: f(np.mod(g, 360))


def polar_xy(pts, vivo=False):
    """Contorno em planta (metade direita, da frente para trás) → raio por ângulo em torno de (0, 65)."""
    d = {}
    for x, y in pts:
        g, r = np.degrees(np.arctan2(x, 65 - y)), np.hypot(x, y - 65)
        d[round(g % 360, 3)] = r
        d[round(-g % 360, 3)] = r
    if not vivo:
        return polar(d.items())
    a = np.array(sorted(d.items()), float)
    a = np.vstack([a[-3:] - [360, 0], a, a[:3] + [360, 0]])
    f = PchipInterpolator(a[:, 0], a[:, 1])
    return lambda g: f(np.mod(g, 360))


def cantos(pts, passo=0.3):
    """Contorno fechado com cantos arredondados: [(x, y, raio), …]."""
    p = np.array([q[:2] for q in pts], float)
    r = [q[2] if len(q) > 2 else 0 for q in pts]
    n, out = len(p), []
    for i in range(n):
        a, b, c = p[i - 1], p[i], p[(i + 1) % n]
        u, v = a - b, c - b
        lu, lv = np.linalg.norm(u), np.linalg.norm(v)
        if r[i] <= 0 or lu < 1e-9 or lv < 1e-9:
            out.append(b)
            continue
        u, v = u / lu, v / lv
        ang = math.acos(np.clip(u @ v, -1, 1))
        if ang > math.pi - 1e-3:
            out.append(b)
            continue
        d = min(r[i] / math.tan(ang / 2), lu * .499, lv * .499)
        rr = d * math.tan(ang / 2)
        cen = b + (u + v) / np.linalg.norm(u + v) * rr / math.sin(ang / 2)
        a0 = b + u * d - cen
        a1 = b + v * d - cen
        t0 = math.atan2(a0[1], a0[0])
        dt = (math.atan2(a1[1], a1[0]) - t0 + math.pi) % (2 * math.pi) - math.pi
        k = max(3, int(abs(dt) * rr / passo) + 2)
        for s in np.linspace(0, 1, k):
            t = t0 + dt * s
            out.append(cen + rr * np.array([math.cos(t), math.sin(t)]))
    return reamostra(np.array(out), passo)


def reamostra(p, passo, fechado=True):
    p = np.asarray(p, float)
    if fechado:
        p = np.vstack([p, p[:1]])
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=1))]
    m = np.r_[True, np.diff(s) > 1e-9]
    p, s = p[m], s[m]
    n = max(12, int(round(s[-1] / passo)))
    t = np.linspace(0, s[-1], n + 1)
    q = np.stack([np.interp(t, s, p[:, i]) for i in range(p.shape[1])], 1)
    return q[:-1] if fechado else q


def fio(pts, passo=.35):
    """Curva aberta e lisa passando por todos os pontos."""
    p = np.array(pts, float)
    t = np.r_[0, np.cumsum(np.sqrt(np.linalg.norm(np.diff(p, axis=0), axis=1)))]
    f = CubicSpline(t, p)
    return reamostra(f(np.linspace(0, t[-1], 400)), passo, False)


def suave(v, k=3, volta=1):
    for _ in range(volta):
        v = sum(np.roll(v, i, 0) for i in range(-k, k + 1)) / (2 * k + 1)
    return v


# ───────────── superfície ─────────────
class Superficie:
    """campo(P)->valor (negativo dentro). `centro` enxerga toda a superfície."""

    def __init__(s, campo, centro, escala=(1, .55, 1), alcance=90):
        s.f, s.c, s.e, s.alc = campo, np.array(centro, float), np.array(escala, float), alcance

    h = .02        # passo da derivada; maior em corpos com emendas entre fórmulas

    def normal(s, P):
        h = s.h
        g = np.stack([s.f(P + d) - s.f(P - d) for d in np.eye(3) * h], 1)
        return g / np.maximum(np.linalg.norm(g, axis=1, keepdims=True), 1e-12)

    def raio(s, O, D, a=0.0, b=None):
        """Raiz de f(O + t D) por bisseção, t em [a, b]."""
        lo = np.full(len(O), a, float)
        hi = np.full(len(O), s.alc if b is None else b, float)
        for _ in range(38):
            m = (lo + hi) / 2
            d = s.f(O + D * m[:, None]) < 0
            lo, hi = np.where(d, m, lo), np.where(d, hi, m)
        return O + D * ((lo + hi) / 2)[:, None]

    # mapa plano sem costura (azimutal, visto do centro)
    def plano(s, P):
        d = (P - s.c) * s.e
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        z = np.arccos(np.clip(d[:, 2], -1, 1))
        h = np.maximum(np.hypot(d[:, 0], d[:, 1]), 1e-9)
        return np.stack([d[:, 0] / h * z, d[:, 1] / h * z], 1) * 34

    def ergue(s, uv):
        uv = np.asarray(uv, float) / 34
        z = np.hypot(uv[:, 0], uv[:, 1])
        k = np.where(z > 1e-9, np.sin(z) / np.maximum(z, 1e-9), 1)
        d = np.stack([uv[:, 0] * k, uv[:, 1] * k, np.cos(z)], 1) / s.e
        d /= np.linalg.norm(d, axis=1, keepdims=True)
        return s.raio(np.repeat(s.c[None], len(d), 0), d)

    # projeções de desenho → superfície
    def de_cima(s, xy, z0=0.):
        xy = np.asarray(xy, float)
        O = np.c_[xy, np.full(len(xy), z0)]
        return s.raio(O, np.repeat([[0, 0, 1.]], len(O), 0), 0, 60)

    def de_lado(s, yz, lado):
        yz = np.asarray(yz, float)
        O = np.c_[np.zeros(len(yz)), yz]
        return s.raio(O, np.repeat([[lado, 0, 0.]], len(O), 0), 0, 60)


class Corpo:
    """Corpo de mouse: topo (perfil T × seção superelíptica) sobre saia RA→RB.

    T altura do topo · Z0 altura da maior largura · ZS altura da borda de baixo ·
    PE quão quadrada é a seção · RA/RB contornos em planta (em Z0 e em ZS) ·
    y0: até onde a frente é só o queixo · quina: ângulo em que o queixo vira lateral.
    """

    def __init__(s, T, Z0, ZS, PE, RA, RB, y0, fim, quina=(14, 48), curva_lado=2.):
        s.T, s.Z0, s.ZS, s.PE, s.RA, s.RB, s.y0, s.fim, s.quina, s.cl = T, Z0, ZS, PE, RA, RB, y0, fim, quina, curva_lado
        g = np.linspace(np.degrees(np.arctan2(28, 65 - y0)) - 1, 180, 900)
        y, x = 65 - RA(g) * np.cos(np.radians(g)), RA(g) * np.sin(np.radians(g))
        o = np.argsort(y)
        s._y, s._x = y[o], x[o]

    def W(s, y):
        return np.interp(y, s._y, s._x)

    def topo(s, P, w, z0, p):
        t = np.maximum(s.T(P[:, 1]) - z0, .05)
        a = np.abs(P[:, 0]) / np.maximum(w, .05)
        b = np.maximum(P[:, 2] - z0, 0) / t
        return (a ** p + b ** p) ** (1 / p) - 1

    def __call__(s, P):
        y, z = P[:, 1], P[:, 2]
        z0, zs = s.Z0(y), s.ZS(y)
        g = np.degrees(np.arctan2(P[:, 0], 65 - y))
        r = np.hypot(P[:, 0], y - 65)
        k = np.clip((z0 - z) / (z0 - zs), 0, 1.15)
        f = np.clip((np.abs(g) - s.quina[0]) / (s.quina[1] - s.quina[0]), 0, 1)
        e = k ** (1.05 + (s.cl - 1.05) * f * f * (3 - 2 * f))
        baixo = r / (s.RA(g) + (s.RB(g) - s.RA(g)) * e) - 1
        alto = s.topo(P, s.W(y), z0, s.PE(y)) + np.maximum(y - s.fim, 0)
        return np.where((y >= s.y0) & (z > z0), alto, baixo)


# ───────────── malhas ─────────────
def objeto(nome, V, F, N=None, mat=None, colecao=None):
    me = bpy.data.meshes.new(nome)
    V = np.asarray(V, float) * [-ESC, ESC, ESC]
    N = None if N is None else np.asarray(N) * [-1, 1, 1]
    me.from_pydata(V.tolist(), [], [list(map(int, f))[::-1] for f in F])
    me.validate(clean_customdata=False)
    for p in me.polygons:
        p.use_smooth = True
    if N is not None and len(me.vertices) == len(N):
        me.normals_split_custom_set_from_vertices(np.asarray(N).tolist())
    me.update()
    o = bpy.data.objects.new(nome, me)
    (colecao or bpy.context.scene.collection).objects.link(o)
    if mat:
        me.materials.append(mat)
    return o


def _borda(sup, C, raio, parede, passos, off, para_dentro, desce=0.):
    """Anéis da borda. Devolve [(P, N)] de fora para dentro e o anel interno."""
    n = len(C)
    Nn = sup.normal(C)
    T = np.roll(C, -1, 0) - np.roll(C, 1, 0)
    T = suave(T / np.maximum(np.linalg.norm(T, axis=1, keepdims=True), 1e-9), 1)
    B = np.cross(Nn, T) * para_dentro
    B /= np.maximum(np.linalg.norm(B, axis=1, keepdims=True), 1e-9)
    raio = np.broadcast_to(np.asarray(raio, float), n)[:, None]
    parede = np.broadcast_to(np.asarray(parede, float), n)[:, None]
    k = np.broadcast_to(np.asarray(desce, float), n)[:, None]
    D = Nn * (1 - k) + np.array([[0, 0, 1.]]) * k           # direção da parede: normal ou vertical
    D /= np.linalg.norm(D, axis=1, keepdims=True)
    an = [(C + Nn * (off - raio) - D * np.maximum(parede - raio, .02), -B), (C + Nn * (off - raio - .02), -B)]
    for a in np.linspace(0, math.pi / 2, passos):
        ins, dep = raio * (1 - math.cos(a)), raio * (1 - math.sin(a))
        Q = C + B * ins
        Q = sup.ergue(sup.plano(Q))
        M = sup.normal(Q) if a > .3 else Nn
        N = -B * math.cos(a) + M * math.sin(a)
        an.append((Q + M * (off - dep), N / np.linalg.norm(N, axis=1, keepdims=True), Q))
    return an


def painel(nome, sup, fora, furos=(), raio=.35, parede=1.4, malha=.9, off=0., mat=None,
           passos=5, relevo=None, fechado=True, desce=0., colecao=None, linhas=()):
    """Recorta um sólido da superfície. fora/furos: contornos 3D sobre ela.

    raio/parede: número ou um valor por ponto do contorno externo.
    relevo(P)->mm: deslocamento extra ao longo da normal (texturas, covas).
    linhas: vincos 3D sobre a superfície; a malha segue cada um, para a quina não serrilhar.
    """
    V, N, F, base = [], [], [], 0
    edges, uv2d, poly = [], [], []
    loops = [(np.asarray(fora, float), 1)] + [(np.asarray(h[0] if isinstance(h, tuple) else h, float), -1) for h in furos]
    ops = [(raio, parede)] + [(h[1] if isinstance(h, tuple) else .3, h[2] if isinstance(h, tuple) and len(h) > 2 else (np.min(parede) if np.ndim(parede) else parede)) for h in furos]
    internos, fundos = [], []
    for (C, _), (r, w) in zip(loops, ops):
        uv = sup.plano(C)
        area = .5 * np.sum(uv[:, 0] * np.roll(uv[:, 1], -1) - np.roll(uv[:, 0], -1) * uv[:, 1])
        ext = C is loops[0][0]
        if (area > 0) != ext:                       # externo anti-horário, furos ao contrário
            C = C[::-1]
            r = r[::-1] if np.ndim(r) else r
            w = w[::-1] if np.ndim(w) else w
        an = _borda(sup, C, r, w, passos, off, 1, (desce if not (area <= 0) or np.ndim(desce) == 0 else desce[::-1]) if ext else 0.)
        n = len(C)
        ids = []
        for a in an:
            V.append(a[0]); N.append(a[1]); ids.append(np.arange(base, base + n)); base += n
        for a, b in zip(ids[:-1], ids[1:]):
            for i in range(n):
                j = (i + 1) % n
                F.append((a[i], a[j], b[j], b[i]))
        Q = an[-1][2]
        internos.append((ids[-1], sup.plano(Q), Q))
        fundos.append((ids[0], w))
    P2 = Polygon(internos[0][1], [h[1] for h in internos[1:]])
    if not P2.is_valid:
        P2 = P2.buffer(0)
    prepare(P2)
    x0, y0, x1, y1 = P2.bounds
    gx, gy = np.meshgrid(np.arange(x0, x1, malha), np.arange(y0, y1, malha * .866))
    gx = gx + (np.arange(gx.shape[0]) % 2)[:, None] * malha / 2
    G = np.c_[gx.ravel(), gy.ravel()]
    G = G[contains_xy(P2, G[:, 0], G[:, 1])]
    bd = np.vstack([i[1] for i in internos])
    G = G[cKDTree(bd).query(G)[0] > malha * .55]
    vin, ev = [], []
    for l in linhas:
        q = sup.plano(np.asarray(l, float))
        ok = contains_xy(P2, q[:, 0], q[:, 1]) & (cKDTree(bd).query(q)[0] > .12)
        k0 = sum(map(len, vin))
        ix = np.cumsum(ok) - 1 + k0
        ev += [(ix[i], ix[i + 1]) for i in range(len(q) - 1) if ok[i] and ok[i + 1]]
        vin.append(q[ok])
    if ev:
        vin = np.vstack(vin)
        G = np.vstack([vin, G[cKDTree(vin).query(G)[0] > malha * .5]])
        ev = [(a + len(bd), b + len(bd)) for a, b in ev]
    bi = np.concatenate([i[0] for i in internos])
    ed, k = [], 0
    for i in internos:
        m = len(i[0]); ed += [(k + a, k + (a + 1) % m) for a in range(m)]; k += m
    pts, ed = np.vstack([bd, G]), ed + ev
    ov, _, of, orig, _, _ = delaunay_2d_cdt([tuple(p) for p in pts], ed, [], 0, 1e-7)
    src = [o[0] if len(o) else -1 for o in orig]
    ov = np.array([[a.x, a.y] for a in ov])
    PG = sup.ergue(G) if len(G) else np.zeros((0, 3))
    NG = sup.normal(PG) if len(G) else np.zeros((0, 3))
    PG0 = PG + NG * off
    V.append(PG0); N.append(NG)
    mapa = np.r_[bi, np.arange(base, base + len(G))]
    base += len(G)
    tris = []
    for t in of:
        c = ov[list(t)].mean(0)
        if min(src[i] for i in t) < 0 or not contains_xy(P2, c[0], c[1]):
            continue
        tris.append(tuple(mapa[src[i]] for i in t))
    F += tris
    V_, N_ = np.vstack(V), np.vstack(N)
    if relevo is not None:
        d = relevo(V_)
        sel = np.zeros(len(V_), bool); sel[mapa] = True
        V_ = V_ + N_ * np.where(sel, d, 0)[:, None]
    if fechado:                                     # face de dentro: mesma malha recuada
        w = np.full(len(mapa), float(np.min(parede) if np.ndim(parede) else parede))
        ini = len(V_)
        inv = {int(m): ini + i for i, m in enumerate(mapa)}
        prof = np.r_[np.concatenate([np.broadcast_to(np.asarray(f[1], float), len(f[0])) for f in fundos]), np.full(len(G), w[0] if len(w) else 1)]
        baseP = np.vstack([np.vstack([i[2] for i in internos]), PG])
        Mn = np.vstack([sup.normal(np.vstack([i[2] for i in internos])), NG])
        V_ = np.vstack([V_, baseP + Mn * (off - prof[:, None])])
        N_ = np.vstack([N_, -Mn])
        F += [(inv[int(c)], inv[int(b)], inv[int(a)]) for a, b, c in tris]
        for (fi, _), (ii, _, _) in zip(fundos, internos):
            m = len(fi)
            for i in range(m):
                j = (i + 1) % m
                F.append((fi[j], fi[i], inv[int(ii[i])], inv[int(ii[j])]))
    return objeto(nome, V_, F, N_ if relevo is None else None, mat, colecao)


def torno(nome, perfil, eixo='x', centro=(0, 0, 0), seg=96, mat=None, ond=None, colecao=None):
    """Sólido de revolução. perfil fechado [(ao longo do eixo, raio)]. ond(ang, i)->Δraio."""
    p = np.array(perfil, float)
    n = len(p)
    V, F = [], []
    for k in range(seg):
        a = 2 * math.pi * k / seg
        for i, (u, r) in enumerate(p):
            r = r + (ond(a, i) if ond else 0)
            c, s = r * math.cos(a), r * math.sin(a)
            V.append({'x': (u, c, s), 'z': (c, s, u), 'y': (c, u, s)}[eixo])
    for k in range(seg):
        q = (k + 1) % seg
        for i in range(n):
            j = (i + 1) % n
            f = (k * n + i, k * n + j, q * n + j, q * n + i)
            F.append(f if eixo != 'y' else f[::-1])
    o = objeto(nome, np.array(V) + np.array(centro), F, None, mat, colecao)
    arestas(o)
    return o


def prisma(nome, contorno, z0, z1, raio=.2, furos=(), mat=None, plano='xy', colecao=None, passos=4):
    """Chapa: contorno 2D extrudado de z0 a z1, com a borda de z1 arredondada."""
    d = 1 if z1 > z0 else -1
    pol = Polygon(contorno, furos)
    if not pol.is_valid:
        pol = pol.buffer(0)
    if pol.geom_type != 'Polygon':
        pol = max(pol.geoms, key=lambda g: g.area)
    V, F, base = [], [], 0
    aneis = []
    for ext, L in [(1, pol.exterior)] + [(-1, h) for h in pol.interiors]:
        c = np.array(L.coords)[:-1]
        a = .5 * np.sum(c[:, 0] * np.roll(c[:, 1], -1) - np.roll(c[:, 0], -1) * c[:, 1])
        if (a > 0) != (ext > 0):
            c = c[::-1]
        t0 = c - np.roll(c, 1, 0); t1 = np.roll(c, -1, 0) - c
        t0 /= np.linalg.norm(t0, axis=1, keepdims=True); t1 /= np.linalg.norm(t1, axis=1, keepdims=True)
        n0 = np.c_[-t0[:, 1], t0[:, 0]]; n1 = np.c_[-t1[:, 1], t1[:, 0]]
        b = n0 + n1; b /= np.maximum((b * n0).sum(1, keepdims=True), .3)
        n = len(c); ids = []
        prof = [(0, z0)] + [(raio * (1 - math.cos(q)), z1 - d * raio * (1 - math.sin(q))) for q in np.linspace(0, math.pi / 2, passos)]
        for ins, z in prof:
            V.append(np.c_[c + b * ins, np.full(n, z)]); ids.append(np.arange(base, base + n)); base += n
        for p, q in zip(ids[:-1], ids[1:]):
            F += [(p[i], p[(i + 1) % n], q[(i + 1) % n], q[i])[::d] for i in range(n)]
        aneis.append((ids[0], ids[-1], c, c + b * raio))
    for qual, sent in ((1, 1), (0, -1)):
        pts = np.vstack([a[2 + qual] for a in aneis]); idx = np.concatenate([a[qual] for a in aneis])
        ed, k = [], 0
        for a in aneis:
            m = len(a[0]); ed += [(k + i, k + (i + 1) % m) for i in range(m)]; k += m
        pp = Polygon(aneis[0][2 + qual], [a[2 + qual] for a in aneis[1:]]).buffer(0)
        ov, _, of, orig, _, _ = delaunay_2d_cdt([tuple(p) for p in pts], ed, [], 0, 1e-7)
        for t in of:
            if any(not orig[i] for i in t):
                continue
            q = np.mean([[ov[i].x, ov[i].y] for i in t], 0)
            if contains_xy(pp, q[0], q[1]):
                f = tuple(int(idx[orig[i][0]]) for i in t)
                F.append(f if sent * d > 0 else f[::-1])
    V = np.vstack(V)
    if plano == 'xz':
        V = V[:, [0, 2, 1]]; F = [f[::-1] for f in F]
    elif plano == 'yz':
        V = V[:, [2, 0, 1]]
    o = objeto(nome, V, F, None, mat, colecao)
    arestas(o)
    return o


def arestas(o, graus=38):
    """Mantém arestas vivas acima do ângulo dado."""
    me = o.data
    import bmesh
    b = bmesh.new(); b.from_mesh(me)
    for e in b.edges:
        if len(e.link_faces) == 2 and e.calc_face_angle(0) > math.radians(graus):
            e.smooth = False
    b.to_mesh(me); b.free()


def ret(cx, cy, w, h, r=0, passo=.3):
    return cantos([(cx - w / 2, cy - h / 2, r), (cx + w / 2, cy - h / 2, r), (cx + w / 2, cy + h / 2, r), (cx - w / 2, cy + h / 2, r)], passo)


def circ(cx, cy, r, n=64):
    t = np.linspace(0, 2 * math.pi, n, endpoint=False)
    return np.c_[cx + r * np.cos(t), cy + r * np.sin(t)]


def texto(txt, fonte, altura, passo=.12):
    """Letras como polígonos [(contorno, [furos])], base em 0,0; altura = maiúscula em mm."""
    from matplotlib.textpath import TextPath
    from matplotlib.font_manager import FontProperties
    fp = FontProperties(fname=fonte)
    H = TextPath((0, 0), 'H', size=100, prop=fp).get_extents().height
    ps = [np.array(p)[:-1] * altura / H for p in TextPath((0, 0), txt, size=100, prop=fp).to_polygons() if len(p) > 3]
    ps = [Polygon(reamostra(p, passo)) for p in ps]
    ps.sort(key=lambda p: -p.area)
    fora = []
    for p in ps:
        for f in fora:
            if f[0].contains(p.representative_point()):
                f[1].append(p); break
        else:
            fora.append((p, []))
    return [(np.array(a.exterior.coords)[:-1], [np.array(b.exterior.coords)[:-1] for b in h]) for a, h in fora]


# ───────────── materiais ─────────────
def srgb(h):
    c = [int(h[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    return tuple(v / 12.92 if v <= .04045 else ((v + .055) / 1.055) ** 2.4 for v in c) + (1,)


def material(nome, cor, rug=.5, metal=0., grao=0., escala=120., emite=0., verniz=0., sub=0., vidro=0.):
    m = bpy.data.materials.new(nome)
    m.use_nodes = True
    nt = m.node_tree
    b = nt.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value = srgb(cor)
    b.inputs['Roughness'].default_value = rug
    b.inputs['Metallic'].default_value = metal
    b.inputs['Coat Weight'].default_value = verniz
    b.inputs['Coat Roughness'].default_value = .08
    b.inputs['Transmission Weight'].default_value = vidro
    if sub:
        b.inputs['Subsurface Weight'].default_value = sub
        b.inputs['Subsurface Radius'].default_value = (.06, .05, .045)
    if emite:
        b.inputs['Emission Color'].default_value = srgb(cor)
        b.inputs['Emission Strength'].default_value = emite
    if grao:                                          # microtextura do plástico injetado
        c = nt.nodes.new('ShaderNodeTexCoord'); n = nt.nodes.new('ShaderNodeTexNoise'); u = nt.nodes.new('ShaderNodeBump')
        n.inputs['Scale'].default_value = escala; n.inputs['Detail'].default_value = 3
        u.inputs['Strength'].default_value = grao; u.inputs['Distance'].default_value = .004
        nt.links.new(c.outputs['Object'], n.inputs['Vector']); nt.links.new(n.outputs['Fac'], u.inputs['Height'])
        nt.links.new(u.outputs['Normal'], b.inputs['Normal'])
    return m


def trama(m, passo, fundo):
    """Pirâmides em relevo na lateral (plano y–z), feitas no material: nítidas de qualquer distância."""
    nt = m.node_tree
    N, L = nt.nodes.new, nt.links.new

    def conta(op, a, b=None):
        n = N('ShaderNodeMath'); n.operation = op
        for i, v in enumerate((a, b)):
            if v is None:
                continue
            if isinstance(v, (int, float)):
                n.inputs[i].default_value = v
            else:
                L(v, n.inputs[i])
        return n.outputs[0]
    c = N('ShaderNodeTexCoord'); x = N('ShaderNodeSeparateXYZ'); L(c.outputs['Object'], x.inputs[0])
    y, z = x.outputs[1], x.outputs[2]
    k = 1 / (passo * ESC)
    onda = lambda v: conta('PINGPONG', conta('MULTIPLY', v, k), .5)
    h = conta('MINIMUM', onda(conta('ADD', y, z)), onda(conta('SUBTRACT', y, z)))
    b = N('ShaderNodeBump'); b.inputs['Strength'].default_value = 1; b.inputs['Distance'].default_value = fundo * ESC * 2
    L(h, b.inputs['Height']); L(b.outputs['Normal'], nt.nodes['Principled BSDF'].inputs['Normal'])
    return m


# ───────────── estúdio ─────────────
def limpa():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def olha(o, alvo):
    from mathutils import Vector
    o.rotation_euler = (Vector(alvo) - o.location).to_track_quat('-Z', 'Y').to_euler()


def estudio(chao=True, fundo='#3b3f46', forca=1.0, luzes=None):
    """Softboxes grandes: uma principal de lado, um contraluz e um teto – como nas fotos de produto."""
    sc = bpy.context.scene
    w = bpy.data.worlds.new('mundo'); sc.world = w; w.use_nodes = True
    bg = w.node_tree.nodes['Background']
    bg.inputs[0].default_value = srgb('#c8d0dc'); bg.inputs[1].default_value = .18 * forca
    for nome, pos, tam, e in luzes or (('teto', (-9, 12, 34), (14, 30), 6800), ('esq', (-34, 0, 13), (9, 30), 5200), ('dir', (32, 4, 10), (5, 30), 3600),
                                       ('fundo', (0, 42, 20), (36, 7), 6500), ('frente', (10, -36, 16), (16, 5), 1500)):
        l = bpy.data.lights.new(nome, 'AREA'); l.shape = 'RECTANGLE'; l.size, l.size_y = tam; l.energy = e * forca
        o = bpy.data.objects.new(nome, l); sc.collection.objects.link(o); o.location = pos; olha(o, (0, 6, 1))
    if chao:
        me = bpy.data.meshes.new('chao'); s = 400
        me.from_pydata([(-s, -s, 0), (s, -s, 0), (s, s, 0), (-s, s, 0)], [], [(0, 1, 2, 3)])
        o = bpy.data.objects.new('chao', me); sc.collection.objects.link(o)
        me.materials.append(material('chao', fundo, .55))
    return sc


def camera(pos, alvo, lente=85, orto=None):
    sc = bpy.context.scene
    c = bpy.data.cameras.new('cam'); o = bpy.data.objects.new('cam', c); sc.collection.objects.link(o)
    o.location = pos; olha(o, alvo); c.lens = lente; c.clip_end = 5000
    if orto:
        c.type = 'ORTHO'; c.ortho_scale = orto
    sc.camera = o
    return o


def tira(arq, larg=1280, alt=960, amostras=48, transparente=False):
    sc = bpy.context.scene
    sc.render.engine = 'CYCLES'; sc.cycles.device = 'CPU'
    sc.cycles.samples = amostras; sc.cycles.use_adaptive_sampling = True; sc.cycles.adaptive_threshold = .03
    sc.cycles.use_denoising = True; sc.cycles.denoiser = 'OPENIMAGEDENOISE'
    sc.cycles.max_bounces = 6; sc.cycles.sample_clamp_indirect = 2.5
    sc.cycles.caustics_reflective = sc.cycles.caustics_refractive = False
    sc.render.resolution_x, sc.render.resolution_y, sc.render.resolution_percentage = larg, alt, 100
    sc.render.film_transparent = transparente
    sc.view_settings.view_transform = 'AgX'
    try:
        sc.view_settings.look = 'AgX - Medium High Contrast'
    except TypeError:
        pass
    sc.view_settings.exposure = .3
    sc.render.filepath = arq
    bpy.ops.render.render(write_still=True)
