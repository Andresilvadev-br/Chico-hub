"""Gerador de teclados: cada tecla, legenda, luz e chave é uma peça própria.

Milímetros; x para a direita, y do fundo (0) para quem usa, z para cima, no plano da placa.
Medido nas fotos: perfil lateral das teclas por fileira, recuos da face de cima, moldura.
"""
import os
import numpy as np
from shapely.geometry import Polygon, LineString, box
from shapely.ops import unary_union
from shapely import affinity
import shapely
from nucleo import *

U = 19.05
AQUI = os.path.dirname(os.path.abspath(__file__))
FONTE = lambda n: os.path.join(AQUI, 'fontes', n)

ANSI60 = [
    [('esc', 1)] + [(k, 1) for k in '1234567890'] + [('menos', 1), ('igual', 1), ('backspace', 2)],
    [('tab', 1.5)] + [(k, 1) for k in 'qwertyuiop'] + [('abre', 1), ('fecha', 1), ('barra_inv', 1.5)],
    [('caps', 1.75)] + [(k, 1) for k in 'asdfghjkl'] + [('ponto_virg', 1), ('aspas', 1), ('enter', 2.25)],
    [('shift_e', 2.25)] + [(k, 1) for k in 'zxcvbnm'] + [('virgula', 1), ('ponto', 1), ('barra', 1), ('shift_d', 2.75)],
]
SIMB = {'menos': '- _', 'igual': '= +', 'abre': '[ {', 'fecha': '] }', 'barra_inv': '\\ |', 'ponto_virg': '; :', 'aspas': "' \"", 'virgula': ', <', 'ponto': '. >', 'barra': '/ ?',
        **{k: f'{k} {s}' for k, s in zip('1234567890', '!@#$%^&*()')}}


# ───────────── malhas ─────────────
def anel(cx, cy, hw, hd, r, m=6, lx=14, ly=5):
    """Retângulo arredondado com número fixo de pontos (sempre casa com outro anel)."""
    r = max(min(r, hw - 1e-3, hd - 1e-3), 1e-3)
    P = []
    for (sx, sy, a0, n) in ((1, 1, 0, lx), (-1, 1, 90, ly), (-1, -1, 180, lx), (1, -1, 270, ly)):
        a = np.radians(np.linspace(a0, a0 + 90, m))
        c = np.c_[cx + sx * (hw - r) + r * np.cos(a), cy + sy * (hd - r) + r * np.sin(a)]
        P.append(c)
        nx = {0: (-1, 1, 90), 90: (-1, -1, 180), 180: (1, -1, 270), 270: (1, 1, 0)}[a0]
        q = np.radians(nx[2])
        f = np.array([cx + nx[0] * (hw - r) + r * np.cos(q), cy + nx[1] * (hd - r) + r * np.sin(q)])
        t = np.linspace(0, 1, n + 2)[1:-1, None]
        P.append(c[-1] * (1 - t) + f * t)
    return np.vstack(P)


def pele(aneis, tampa0=False, tampa1=False):
    n = len(aneis[0]); V = np.vstack(aneis); F = []
    for i in range(len(aneis) - 1):
        a = i * n + np.arange(n); b = i * n + (np.arange(n) + 1) % n
        F += np.c_[a, b, b + n, a + n].tolist()
    if tampa0:
        F.append(list(range(n))[::-1])
    if tampa1:
        k = (len(aneis) - 1) * n; F.append(list(range(k, k + n)))
    return V, F


def soma(*partes):
    V, F, k = [], [], 0
    for v, f in partes:
        V.append(v); F += [[i + k for i in q] for q in f]; k += len(v)
    return np.vstack(V), F


def triangula(pol, passo=.9):
    """Polígono (com furos) → triângulos pequenos, para acompanhar a curva da tecla."""
    V, F = [], []
    for g in getattr(pol, 'geoms', [pol]):
        if g.is_empty or g.area < 1e-4:
            continue
        g = g.simplify(.012).segmentize(passo)
        for t in shapely.constrained_delaunay_triangles(g).geoms:
            c = np.array(t.exterior.coords)[:3]
            a, b = c[1] - c[0], c[2] - c[0]
            if a[0] * b[1] - a[1] * b[0] < 0:
                c = c[::-1]
            F.append([len(V) + i for i in range(3)]); V += c.tolist()
    return np.array(V).reshape(-1, 2), F


# ───────────── legendas (polígonos com origem no centro) ─────────────
_mem = {}


def letra(txt, fonte, alt, larg=1., peso=0.):
    k = (txt, fonte, alt, larg, peso)
    if 'chakra' in fonte and k not in _mem and set(txt) & set('&*'):          # nesta fonte o & parece 8 e o * some
        p = [letra(c, 'montserrat-600.ttf' if c in '&*' else fonte, alt, larg * (.95 if c in '&*' else 1), peso) for c in txt]
        x, g = 0, []
        for q in p:
            b = q.bounds; g.append(affinity.translate(q, x - b[0], 0)); x += b[2] - b[0] + alt * .14
        _mem[k] = affinity.translate(unary_union(g), -(x - alt * .14) / 2, 0)
    if k not in _mem:
        p = unary_union([Polygon(a, h).buffer(0) for a, h in texto(txt, FONTE(fonte), alt, .1)])
        p = affinity.scale(p, larg, 1, origin=(0, 0)).buffer(peso)
        b = p.bounds
        _mem[k] = affinity.translate(p, -(b[0] + b[2]) / 2, -alt / 2)
    return _mem[k]


def traco(pts, e, ponta='square', junta='mitre'):
    return LineString(pts).buffer(e / 2, cap_style=ponta, join_style=junta)


def simbolo(n, e=.42):
    t = lambda *p: traco(p, e)
    S = {
        'seta_esq': lambda: unary_union([t((-2, 0), (2.6, 0)), Polygon([(-3, 0), (-1.5, 1.05), (-1.5, -1.05)])]),
        'enter': lambda: unary_union([t((-2.2, -.35), (2.6, -.35), (2.6, 1.0)), Polygon([(-3.1, -.35), (-1.5, .65), (-1.5, -1.35)])]),
        'tab': lambda: unary_union([t((-1.2, .85), (1.9, .85)), Polygon([(-2, .85), (-.8, 1.6), (-.8, .1)]), t((-2.3, 1.55), (-2.3, .15)), t((-1.9, -.85), (1.2, -.85)), Polygon([(2, -.85), (.8, -1.6), (.8, -.1)]), t((2.3, -1.55), (2.3, -.15))]),
        'cima': lambda: _oca([(0, 1.7), (1.6, .1), (.75, .1), (.75, -1.5), (-.75, -1.5), (-.75, .1), (-1.6, .1)], e),
        'baixo': lambda: _oca([(0, -1.7), (1.6, -.1), (.75, -.1), (.75, 1.5), (-.75, 1.5), (-.75, -.1), (-1.6, -.1)], e),
        'windows': lambda: unary_union([affinity.skew(box(x, y, x + 1.72, y + 1.72), 0, 5) for x in (-1.85, .13) for y in (-1.85, .13)]),
        'menu': lambda: unary_union([box(-1.7, -2, 1.7, 2).difference(box(-1.3, -1.6, 1.3, 1.6))] + [box(-.85, y - .17, .85, y + .17) for y in (-.85, 0, .85)]),
        'espaco': lambda: box(-2.6, -.2, 2.6, .2),
        'traco_longo': lambda: traco([(-6.6, 0), (6.6, 0)], .5, 'round'),
        'tri_e': lambda: Polygon([(-1, 0), (.8, .62), (.8, -.62)]), 'tri_d': lambda: Polygon([(1, 0), (-.8, .62), (-.8, -.62)]),
        'tri_c': lambda: Polygon([(0, .7), (1, -.5), (-1, -.5)]), 'tri_b': lambda: Polygon([(0, -.7), (1, .5), (-1, .5)]),
        'anterior': lambda: unary_union([Polygon([(-.8, 0), (.7, .6), (.7, -.6)]), box(-1.1, -.6, -.85, .6)]), 'proxima': lambda: unary_union([Polygon([(.8, 0), (-.7, .6), (-.7, -.6)]), box(.85, -.6, 1.1, .6)]),
        'tocar': lambda: unary_union([Polygon([(.1, 0), (-1.3, .6), (-1.3, -.6)]), box(.45, -.6, .7, .6), box(1, -.6, 1.25, .6)]),
        'jogo': lambda: unary_union([shapely.Point(0, 0).buffer(.78).difference(shapely.Point(0, 0).buffer(.55)), traco([(-.5, .5), (.5, -.5)], .24)]),
        'vol_menos': lambda: unary_union([_som(), box(.55, -.12, 1.35, .12)]), 'vol_mais': lambda: unary_union([_som(), box(.55, -.12, 1.35, .12), box(.83, -.4, 1.07, .4)]),
        'sol_menos': lambda: _sol(6, .42), 'sol_mais': lambda: _sol(8, .55),
        'modo': lambda: unary_union([_sol(8, .3), box(-1.5, -.6, -1.3, .6), box(1.3, -.6, 1.5, .6)]),
        'cor_e': lambda: _paleta(-1), 'cor': lambda: _paleta(0), 'cor_d': lambda: _paleta(1),
    }
    return S[n]()


def _oca(p, e):
    p = Polygon(p)
    return p.buffer(e * .35, join_style='mitre').difference(p.buffer(-e * .65, join_style='mitre'))


def _som():
    return Polygon([(-1.2, .28), (-.75, .28), (-.1, .7), (-.1, -.7), (-.75, -.28), (-1.2, -.28)])


def _sol(n, r):
    a = np.arange(n) * 2 * np.pi / n
    return unary_union([shapely.Point(0, 0).buffer(r).difference(shapely.Point(0, 0).buffer(r - .17))] + [traco([(np.cos(q) * (r + .22), np.sin(q) * (r + .22)), (np.cos(q) * (r + .45), np.sin(q) * (r + .45))], .18, 'flat') for q in a])


def _paleta(s):
    c = lambda x, y: shapely.Point(x, y).buffer(.5)
    A = [c(-.42, -.25), c(.42, -.25), c(0, .42)]
    cheio = {-1: [0], 0: [2], 1: [1]}[s]
    return unary_union([q if i in cheio else q.difference(q.centroid.buffer(.34)) for i, q in enumerate(A)])


# ───────────── tecla ─────────────
class Tecla:
    """Bloco da tecla: base 18,1 mm, face de cima côncava (ou convexa no espaço), quinas suaves.

    perfil: alturas (fundo, frente) · rec: recuos (lados, fundo, frente) · cova: profundidade ·
    f: raio da borda de cima · rt: raio dos cantos da face de cima.
    """

    def __init__(s, cx, cy, larg, z0, perfil, rec, cova=.75, f=.7, rt=1.7, convexa=False, folga=.475):
        s.cx, s.cy, s.z0, s.f, s.rt, s.convexa, s.cova = cx, cy, z0, f, rt, convexa, cova
        s.hw, s.hd = larg * U / 2 - folga, U / 2 - folga
        s.hb, s.hf = perfil
        s.tw = s.hw - rec[0]; s.y0 = cy - s.hd + rec[1]; s.y1 = cy + s.hd - rec[2]
        s.tc, s.td = (s.y0 + s.y1) / 2, (s.y1 - s.y0) / 2

    def topo(s, x, y):
        t = np.clip((y - s.y0) / (s.y1 - s.y0), -.2, 1.2)
        h = s.hb + (s.hf - s.hb) * t
        if s.convexa:
            v = np.clip((y - s.tc) / s.td, -1.2, 1.2)
            return h - s.cova * v ** 2
        q = np.clip((s.tw - np.abs(x - s.cx)) / 6.4, 0, 1)
        return h - s.cova * (1 - (1 - q) ** 2)

    def corte(s, h):
        """Contorno (cx,cy,hw,hd,r) da parede na altura relativa h (0 base … 1 topo)."""
        y = s.cy + (s.tc - s.cy) * h
        return s.cx, y, s.hw + (s.tw - s.hw) * h, s.hd + (s.td - s.hd) * h, .75 + (s.rt - .75) * h

    def malha(s):
        hm = (s.hb + s.hf) / 2
        A = []
        lx = int(np.clip(s.hw * 1.6, 12, 40))
        an = lambda c, d=0.: anel(c[0], c[1], c[2] - d, c[3] - d, c[4] - d, lx=lx)
        z = lambda p, h: np.c_[p, np.full(len(p), h)]
        # avesso: parede de 1,3 mm e teto
        c = s.corte(0)
        A += [z(an(s.corte(.7), 1.4), s.z0 + hm - 2.2), z(an(c, 1.3), s.z0), z(an(c, .15), s.z0), z(an(c), s.z0 + .15)]
        for t in (.35, .7):
            A.append(z(an(s.corte(t)), s.z0 + t * (hm - s.f)))
        for a in np.radians(np.linspace(12, 90, 7)):
            d = s.f * (1 - np.sin(a)); p = an(s.corte(1 - d / hm), s.f * (1 - np.cos(a)))
            A.append(np.c_[p, s.z0 + s.topo(p[:, 0], p[:, 1]) - d])
        lim = min(s.tw, s.td)
        for d in np.r_[np.linspace(s.f, lim, 9)[1:-1], lim - .02]:
            p = an(s.corte(1), d); A.append(np.c_[p, s.z0 + s.topo(p[:, 0], p[:, 1])])
        return pele(A, True, True)

    # assentar legendas
    def em_cima(s, uv, alto=.035):
        x, y = uv[:, 0], uv[:, 1]
        return np.c_[x, y, s.z0 + s.topo(x, y) + alto]

    def na_frente(s, uv, alto=.045):
        """uv: x e distância v (mm, para cima) medida na rampa da frente a partir da base."""
        d = s.cy + s.hd - s.y1; c = np.hypot(d, s.hf)
        t = uv[:, 1] / c
        return np.c_[uv[:, 0], s.cy + s.hd - d * t + alto * s.hf / c, s.z0 + s.hf * t + alto * d / c]

    def rampa(s):
        return np.hypot(s.cy + s.hd - s.y1, s.hf)


# ───────────── teclado ─────────────
class Pose:
    """Inclina o conjunto e apoia na mesa."""

    def __init__(s, graus, prof):
        s.a, s.p, s.dz = np.radians(graus), prof, 0.

    def __call__(s, V):
        V = np.asarray(V, float); c, n = np.cos(s.a), np.sin(s.a)
        y = V[:, 1] - s.p
        return np.c_[V[:, 0], s.p + y * c + V[:, 2] * n, -y * n + V[:, 2] * c + s.dz]


def arco_iris(nome, cores, forca, w, base='#e8e8ec', rug=.4, inclina=0., ilumina=None):
    """Luz em gradiente ao longo do teclado (x em mm). cores: [(posição 0-1, hex)]."""
    m = material(nome, base, rug)
    nt = m.node_tree; N, L = nt.nodes.new, nt.links.new
    c = N('ShaderNodeTexCoord'); s = N('ShaderNodeSeparateXYZ'); L(c.outputs['Object'], s.inputs[0])
    a = N('ShaderNodeMath'); a.operation = 'MULTIPLY_ADD'; a.inputs[1].default_value = inclina; L(s.outputs[1], a.inputs[0]); L(s.outputs[0], a.inputs[2])
    r = N('ShaderNodeMapRange'); r.inputs['From Min'].default_value = 0; r.inputs['From Max'].default_value = -w * ESC; L(a.outputs[0], r.inputs['Value'])
    k = N('ShaderNodeValToRGB'); L(r.outputs[0], k.inputs[0]); e = k.color_ramp.elements
    while len(e) < len(cores):
        e.new(.5)
    for q, (p, h) in zip(e, cores):
        q.position = p
    for q, (p, h) in zip(sorted(e, key=lambda q: q.position), cores):
        q.color = srgb(h)
    b = nt.nodes['Principled BSDF']; L(k.outputs[0], b.inputs['Emission Color']); b.inputs['Emission Strength'].default_value = forca
    if ilumina:                                       # o que a câmera vê e o quanto clareia em volta são ajustados à parte
        q = N('ShaderNodeLightPath'); x = N('ShaderNodeMapRange'); x.inputs['To Min'].default_value = ilumina; x.inputs['To Max'].default_value = forca
        L(q.outputs['Is Camera Ray'], x.inputs['Value']); L(x.outputs[0], b.inputs['Emission Strength'])
    return m


def caixa(w, d, r, perfil, pose, nome, mat, m=12):
    """Moldura por revolução do contorno: perfil = [(recuo, z)] ou [(recuo, z_frente, z_fundo)]."""
    A = []
    for q in perfil:
        o, zf, zb = (q[0], q[1], q[1]) if len(q) == 2 else q
        p = anel(w / 2, d / 2, w / 2 - o, d / 2 - o, max(r - o, .4), m, 24, 12)
        A.append(np.c_[p, zb + (zf - zb) * p[:, 1] / d])
    V, F = pele(A, False, True)
    o = objeto(nome, pose(V), [f[::-1] for f in F], None, mat); arestas(o, 28)
    return o


def switch(cx, cy, h=5.9):
    q = lambda hw, z, r=.8: np.c_[anel(cx, cy, hw, hw, r, 3, 2, 2), np.full(4 * 3 + 8, z)]
    caixa_ = pele([q(7.8, 0), q(7.8, .9), q(7, 1.1), q(6.1, h - .3), q(5.7, h)], False, True)
    h1 = np.c_[anel(cx, cy, 2.05, .62, .15, 3, 1, 1), np.full(16, h)]; h2 = h1 + [0, 0, 3.4]
    v1 = np.c_[anel(cx, cy, .55, 2.05, .15, 3, 1, 1), np.full(16, h)]; v2 = v1 + [0, 0, 3.4]
    return caixa_, soma(pele([h1, h2], False, True), pele([v1, v2], False, True))


def vira(m):
    return m[0], [f[::-1] for f in m[1]]


# ───────────── montagem comum ─────────────
def alinha60(x0, y0, ultima):
    """(nome, x, y, largura, fileira 1-5) de um 60 %; x, y = canto da célula."""
    L = []
    for r, fila in enumerate(ANSI60 + [ultima]):
        x = x0
        for n, w in fila:
            L.append((n, x, y0 + r * U, w, r + 1)); x += w * U
    return L


def alinha_tkl(x0, y0, vao_f, ultima, vao=.25):
    """TKL: fileira F, bloco principal e navegação. vao_f: folga entre a fileira F e os números (mm)."""
    xn = x0 + (15 + vao) * U; y1 = y0 + U + vao_f
    L = [('esc', x0, y0, 1, 0)] + [(f'f{i + 1}', x0 + (2 + i + .5 * (i // 4)) * U, y0, 1, 0) for i in range(12)]
    L += [(n if n != 'esc' else 'crase', *q) for n, *q in alinha60(x0, y1, ultima)]
    for r, ns in enumerate((('prtsc', 'scrlk', 'pause'), ('ins', 'home', 'pgup'), ('del', 'end', 'pgdn'), (), (None, 'cima', None), ('esq', 'baixo', 'dir'))):
        L += [(n, xn + i * U, y0 if r == 0 else y1 + (r - 1) * U, 1, r) for i, n in enumerate(ns) if n]
    return L


class Kit:
    """Acumula as peças de um teclado: tecla, legendas, luz e chave de cada posição."""

    def __init__(s, pose, z0, folga=.475, f=.55, rt=1.1):
        s.P, s.pose, s.z0, s.folga, s.f, s.rt, s.sw, s.ha = {}, pose, z0, folga, f, rt, [], []

    def tecla(s, n, x, y, w, per, rec, mat, luz, zl=-.7, cova=.6, convexa=False, lado_luz=8.3):
        """x, y: canto da célula. Devolve a Tecla para as legendas."""
        cx, cy = x + w * U / 2, y + U / 2
        t = Tecla(cx, cy, w, s.z0, per, rec, cova, s.f, s.rt, convexa, s.folga); t.cel = y
        V, F = vira(t.malha())
        s.P[f'tecla_{n}'] = objeto(f'tecla_{n}', s.pose(V), F, None, mat); arestas(s.P[f'tecla_{n}'], 50)
        a, b = switch(cx, cy); s.sw.append(vira(a)); s.ha.append(vira(b))
        if luz:
            q = np.c_[anel(cx, cy, lado_luz, lado_luz, .8, 2, 1, 1), np.full(12, zl)]
            s.P[f'luz_{n}'] = objeto(f'luz_{n}', s.pose(q), [list(range(12))[::-1]], None, luz)
        if n in ('f', 'j'):
            k = np.array(traco([(cx - 1.8, t.y1 - 1.6), (cx + 1.8, t.y1 - 1.6)], .55, 'round').exterior.coords)[:-1]
            s.P[f'guia_{n}'] = objeto(f'guia_{n}', s.pose(np.vstack([t.em_cima(k, -.1), t.em_cima(k, .32)])), pele([np.zeros((len(k), 3))] * 2, False, True)[1], None, mat); arestas(s.P[f'guia_{n}'], 40)
        return t

    def legenda(s, nome, t, g, dy, mat, dx=0.):
        """g: desenho com y para cima; dy: distância do centro ao alto da célula (mm)."""
        v, f = triangula(affinity.scale(g, 1, -1, origin=(0, 0)))
        s.P[nome] = objeto(nome, s.pose(t.em_cima(v + [t.cx + dx, t.cel + dy])), f, None, mat)

    def plano(s, nome, g, x, y, z, mat):
        v, f = triangula(affinity.scale(g, 1, -1, origin=(0, 0)))
        s.P[nome] = objeto(nome, s.pose(np.c_[v + [x, y], np.full(len(v), z)]), f, None, mat)

    def chaves(s, caixa_, haste):
        for n, l, m in (('switches', s.sw, caixa_), ('hastes', s.ha, haste)):
            V, F = soma(*l); s.P[n] = objeto(n, s.pose(V), F, None, m); arestas(s.P[n], 40)


def desenho(arq, nome):
    import json
    return unary_union([Polygon(q[0], q[1:]).buffer(0) for q in json.load(open(os.path.join(AQUI, arq)))[nome]])


def moldado(g, w=5.2, h=3.9, e=.42):
    """Contorno arredondado em volta de um sinal pequeno."""
    b = box(-w / 2, -h / 2, w / 2, h / 2).buffer(-.6).buffer(.6)
    return unary_union([b.difference(b.buffer(-e)), g])
