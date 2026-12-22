"""Logitech G PRO X SUPERLIGHT 2 – 125,0 × 63,5 × 40,0 mm (medidas oficiais).

Os contornos foram medidos nas fotos oficiais (cima, lados, baixo); as linhas de
divisão vistas em duas fotos ao mesmo tempo (cima + lado) dão a curvatura real.
"""
import numpy as np
from shapely.ops import unary_union
from nucleo import *

FONTE = '/usr/share/fonts/opentype/inter/Inter-Medium.otf'
CORES = {
    'branco': dict(casco='#e9eae9', roda='#eceded', marca='#7d8184', lado='#fbfbfb', base='#17181a'),
    'preto': dict(casco='#1a1b1d', roda='#d9dadb', marca='#b2b5b8', lado='#b2b5b8', base='#121314'),
    'rosa': dict(casco='#d4164f', roda='#eceded', marca='#6a2436', lado='#f3799b', base='#17181a'),
}

# altura do topo por y (foto lateral)
T = curva([(-3, 12.4), (0, 14.45), (1, 15.13), (2, 15.8), (4, 17.15), (6, 18.49), (8, 19.83), (10, 21.1), (12, 22.38), (13.8, 23.5),
           (20, 27), (25, 29.6), (30, 32), (38, 35.39), (42, 36.66), (46, 37.75), (50, 38.64), (54, 39.28), (58, 39.72), (62, 39.95),
           (66, 39.97), (70, 39.79), (75, 39.37), (80, 38.6), (90, 36.3), (99, 33.07), (103, 31.11), (107, 28.77), (111, 25.95),
           (114, 23.3), (117, 20.19), (119, 17.74), (121, 14.86), (122.5, 12.34), (123.5, 10.29), (124.3, 8.41), (124.8, 7.04), (125, 6.45)])
Z0 = curva([(0, 10.6), (14, 10.6), (20, 11.3), (40, 13), (60, 13), (90, 11), (110, 8), (125, 6.3)])   # altura da maior largura
ZS = curva([(0, 1.75), (10, 1.8), (30, 1.9), (50, 2.35), (70, 3.2), (90, 4.35), (110, 5.2), (125, 5.65)])  # divisa casco/base
PE = curva([(14, 2.4), (17, 2.27), (20, 2.21), (25, 2.27), (30, 2.36), (40, 2.42), (50, 2.52), (60, 2.52), (75, 2.4), (90, 2.28), (110, 2.14), (125, 2.05)])

# contorno em planta: queixo da frente + silhueta de cima
CIMA = [(28.45, 14.4), (29.19, 16), (29.82, 18), (30.14, 20), (30.46, 23), (30.62, 26), (30.7, 30), (30.54, 35), (30.3, 40), (30.1, 45),
        (29.95, 50), (29.75, 55), (29.62, 60), (29.65, 65), (29.98, 70), (30.54, 75), (31.01, 80), (31.41, 85), (31.49, 90), (31.2, 95),
        (30.38, 100), (29.27, 104), (27.53, 108), (25.71, 111), (23.41, 114), (20.48, 117), (18.02, 119), (15.01, 121), (12, 122.5), (9.23, 123.5),
        (6.22, 124.3), (3.21, 124.8), (0, 125)]
QUEIXO = [(0, 2.25), (5, 2.55), (10, 3.75), (15, 5.85), (20, 8.75), (24, 11.35), (27, 13.4)]


def _polar(pts):
    d = {}
    for x, y in pts:
        g, r = np.degrees(np.arctan2(x, 65 - y)), np.hypot(x, y - 65)
        d[round(g % 360, 3)] = r
        d[round(-g % 360, 3)] = r
    return polar(d.items())


RA = _polar(QUEIXO + CIMA)
_rb = {5: 63.08, 10: 62.68, 15: 62.04, 20: 61.12, 25: 59.44, 50: 37.76, 55: 35.17, 60: 33.15, 65: 31.64, 70: 30.5, 75: 29.65,
       80: 29.1, 85: 28.85, 90: 28.88, 95: 29.25, 100: 29.8, 105: 30.68, 110: 31.88, 115: 33.4, 120: 35.27, 125: 37.6, 130: 40.24, 135: 43.2, 140: 46.24,
       145: 49.16, 150: 51.8, 155: 54, 160: 55.84, 165: 57.4, 170: 58.48, 175: 59.16, 180: 59.44, 0: 63.2}
# frente recuada: a foto de baixo mostra a base em y≈9,7 no meio
_frente = [(0, 9.6), (8, 9.72), (15, 10.45), (20.3, 12.4), (23.6, 15.4), (26, 20), (27.4, 25), (28.2, 30), (28.8, 36)]
RB = polar([(g, r) for g, r in list({**{k: v for k, v in _rb.items() if k > 47}, **{360 - k: v for k, v in _rb.items() if 47 < k < 180}}.items())]
           + [(np.degrees(np.arctan2(s * x, 65 - y)), np.hypot(x, 65 - y)) for x, y in _frente for s in ((1, -1) if x else (1,))])


def ang(P):
    return np.degrees(np.arctan2(P[:, 0], 65 - P[:, 1]))


_g = np.linspace(27.5, 180, 900)
_wy, _wx = 65 - RA(_g) * np.cos(np.radians(_g)), RA(_g) * np.sin(np.radians(_g))
_o = np.argsort(_wy)
W = lambda y: np.interp(y, _wy[_o], _wx[_o])


def cima(P, w, z0, p):
    y = P[:, 1]
    t = np.maximum(T(y) - z0, .05)
    a = np.abs(P[:, 0]) / np.maximum(w, .05)
    b = np.maximum(P[:, 2] - z0, 0) / t
    return (a ** p + b ** p) ** (1 / p) - 1


# vinco que nasce na ponta da frente, passa por cima dos botões laterais e some atrás; pegada levemente côncava
_vz = curva([(14, 13.2), (20, 15.8), (30, 19.9), (40, 23.6), (50, 26.2), (60, 27.2), (75, 25.6), (92, 21)])
_va = curva([(14.5, 0), (19, .42), (35, .55), (55, .42), (75, .18), (92, 0)])


def vinco(y, z):
    d = z - _vz(y)
    s = np.where(d > 0, 1.7, 2.6)
    return _va(y) * np.exp(-(d / s) ** 2) - .5 * np.exp(-((y - 56) / 26) ** 2 - ((z - 15) / 6.5) ** 2)


def casco(P):
    y, z = P[:, 1], P[:, 2]
    z0, zs = Z0(y), ZS(y)
    g = ang(P)
    r = np.hypot(P[:, 0], P[:, 1] - 65)
    k = np.clip((z0 - z) / (z0 - zs), 0, 1.15)
    f = np.clip((np.abs(g) - 14) / 34, 0, 1)
    f = f * f * (3 - 2 * f)                       # 0 = queixo reto, 1 = lateral arredondada
    e = k ** (1.05 + .95 * f)
    baixo = r / (RA(g) + (RB(g) - RA(g)) * e) - 1
    alto = cima(P, W(y), z0, PE(y)) + np.maximum(y - 125, 0)
    return np.where((y >= 13.9) & (z > z0), alto, baixo) - vinco(y, z) / 30 * np.clip((y - 14) / 3, 0, 1)


_wv = curva([(-3, 30.1), (15, 30.1), (20, float(W(20)))])
_zv = curva([(-3, -1), (0, 0), (5, 2), (10, 6), (15, 10.2), (20, 11.3)])
_pv = curva([(-3, 1.8), (0, 1.82), (5, 1.9), (10, 2.1), (15, 2.2), (20, 2.21)])


def teclas(P):
    y = P[:, 1]
    fr = y < 20
    return cima(P, np.where(fr, _wv(y), W(y)), np.where(fr, _zv(y), Z0(y)), np.where(fr, _pv(y), PE(y)))


CASCO = Superficie(casco, (0, 62, 7.5))
TECLAS = Superficie(teclas, (0, 45, 6), (1, .7, 1))
MIOLO = Superficie(lambda P: np.maximum(casco(P) + .075, teclas(P) + .1), (0, 62, 7.5))

LADO = [(24.95, 52.6), (25.3, 50), (25.8, 45), (26.3, 40), (26.72, 35), (27.08, 30), (27.33, 25), (27.45, 20), (27.4, 16)]


def anel_z(raio, z, n=720, y0=0):
    g = np.linspace(0, 360, n, endpoint=False)
    r = raio(g)
    X, Y = r * np.sin(np.radians(g)), 65 - r * np.cos(np.radians(g))
    return np.c_[X, Y, z(Y) if callable(z) else np.full(n, z)]


def monta(cor='branco', um=False):
    """um=True: primeira geração. Mesma carcaça; mudam entrada USB, luz, marca, pés e gravações."""
    c = CORES[cor]
    P = {}
    M = dict(casco=material('plastico_casco', c['casco'], .42, grao=.10, escala=260),
             preto=material('plastico_interno', '#050506', .6), base=material('plastico_base', c['base'], .55, grao=.5, escala=150),
             roda=material('plastico_roda', c['roda'], .3), borr=material('borracha', '#3a3c3d', .72), marca=material('marca', c['marca'], .3, .35),
             lado=material('marca_lateral', c['lado'], .14, 1.), led=material('led', '#2aa8ff' if um else '#04d81c', .3, emite=1.1),
             ptfe=material('ptfe', '#dfe3e8' if cor != 'preto' or um else '#2a2c2f', .38, sub=.15), grav=material('gravado', '#5d6165', .16, .6),
             lente=material('lente', '#0b0d12', .04, verniz=1), azul=material('azul', '#1577a5', .4), metal=material('metal', '#b9bdc2', .25, 1.))

    # ── teclas principais ──
    frente = [(27.42, 13.9), (27.2, 11.9), (25.75, 9.75), (23.5, 7.7), (20.6, 5.65), (16.85, 3.6), (11.7, 1.6), (8.04, .6), (5.8, .12), (3, -.25)]
    # curvas lisas; só o canto entre lateral e frente é vivo
    frente = [tuple(q) for q in np.vstack([fio(frente[:1] + [(27.3, 12.6)], .3), fio(frente[1:], .3)[1:]])]
    lado = [tuple(q) for q in fio(LADO, .5)]
    planta = [(.52, -.38, .5), (.52, 14.1, .5), (4.45, 14.1, 2.9), (4.45, 35.7, 2.9), (.33, 35.7, .4), (.33, 56, .3), (24.5, 56.15, 3.4)] + lado + frente
    ct = cantos(planta, .28)
    fenda = lambda C: np.clip(1 - np.abs(np.abs(C[:, 0]) - 2.6) / 2.6, 0, 1) * ((C[:, 1] > 13.5) & (C[:, 1] < 36.2))
    for nome, s in (('tecla_direita', 1), ('tecla_esquerda', -1)):
        C = TECLAS.de_cima(ct * [s, 1])
        na_fenda = (np.abs(C[:, 0]) < 5) & (C[:, 1] > 13.9) & (C[:, 1] < 35.9)
        raio = suave(np.where(na_fenda, .85, .32), 3)
        fr = np.clip((15.2 - C[:, 1]) / 1.1, 0, 1) * np.clip((np.abs(C[:, 0]) - .7) / 1.5, 0, 1)
        raio = suave(np.maximum(raio, .32 + .75 * fr), 3)
        P[nome] = painel(nome, TECLAS, C, raio=raio, parede=1.5 + 1.4 * suave(fr, 2, 2), desce=.85 * suave(fr, 2, 2), malha=.8, mat=M['casco'])

    # ── casco ──
    g_ = .42                                                   # folga entre peças
    boca = [(24.5 + g_, 56.15 + g_, 3.6)] + [(x + g_, y) for x, y in lado] + [(27.75, 15.2)]
    dir_ = CASCO.de_cima(cantos_abertos(boca, .3))
    canto = CASCO.de_lado([(14.35, 14.7), (14.35, 13.8), (14.4, 12.9), (14.3, 12), (13.9, 11.2), (13.2, 10.6), (12.4, 10.35)], 1)
    dir_ = np.vstack([dir_, canto])
    gg = np.linspace(25.2, 0, 60)
    q = np.array([[RA(a) * np.sin(np.radians(a)), 65 - RA(a) * np.cos(np.radians(a)), 10.25 + .5 * (1 - a / 25.2)] for a in gg])
    q = CASCO.ergue(CASCO.plano(q))
    dir_ = reamostra(np.vstack([dir_, q]), .35, False)
    dir_[:, :] = np.c_[dir_[:, :1], dir_[:, 1:]]
    dir_ = suave_aberta(dir_, 2)
    dir_ = CASCO.ergue(CASCO.plano(dir_))
    esq = dir_[::-1][1:] * [-1, 1, 1]
    BOCA = np.vstack([dir_, esq])
    fora = anel_z(RB, lambda y: ZS(y))
    fora = CASCO.ergue(CASCO.plano(fora))
    lat = [cantos([(39.1, 21, 2.35), (47, 22.95), (55.2, 24.9, .7), (58.6, 19.35, .7), (50, 18.1), (39.9, 15.2, 2.6)], .25),
           cantos([(57.8, 25.25, .7), (66, 25.75), (76.5, 25.2, 2.7), (76.5, 19.1, 2.7), (68, 19.95), (61.1, 19.45, .7)], .25)]
    furos = [(BOCA, .4, 1.5)] + [(CASCO.de_lado(k, -1), .22, 1.5) for k in lat]
    usb = cantos([(-6.4, 9.75, 2.9), (6.4, 9.75, 2.9), (6.4, 2.6, .5), (-6.4, 2.6, .5)], .25)
    if um:
        usb = cantos(USB1, .25)
    O = np.c_[usb[:, 0], np.full(len(usb), 30.), usb[:, 1]]
    usbC = CASCO.raio(O, np.repeat([[0, -1., 0]], len(O), 0), 0, 40)
    furos.append((usbC, .35, 6))
    furos.append((CASCO.de_cima(circ(0, 63.8, .62, 32), 20), .08, .8))
    P['casco'] = painel('casco', CASCO, fora, furos, raio=.25, parede=1.3, malha=.8, mat=M['casco'])

    # ── botões laterais ──
    for nome, k in zip(('lateral_frente', 'lateral_tras'), lat):
        b = np.array(Polygon(k).buffer(-1.5).buffer(1.08).exterior.coords)[:-1]
        P[nome] = painel(nome, CASCO, CASCO.de_lado(reamostra(b, .25), -1), raio=.85, parede=1.8, off=.75, malha=.6, mat=M['casco'], passos=7)

    # ── miolo escuro (fecha as frestas) ──
    fu = ret(0, 6, 10.5, 6.2, 2) if not um else ret(0, 6.2, 30, 9, 2)
    fu = np.c_[fu[:, 0], np.full(len(fu), 30.), fu[:, 1]]
    mf = MIOLO.ergue(MIOLO.plano(anel_z(lambda g: RB(g) - 2, lambda y: ZS(y) + .3)))
    P['miolo'] = painel('miolo', MIOLO, mf, [(MIOLO.de_cima(ret(0, 25, 8.4, 23, 2.5)), .1, 9), (MIOLO.raio(fu, np.repeat([[0, -1., 0]], len(fu), 0), 0, 40), .1, 1)],
                        raio=.1, parede=1, malha=1.6, mat=M['preto'], fechado=False)

    # ── roda ──
    dente = lambda a, i: (.2 * (np.cos(a * 96) > -.15) if 1 <= i <= 6 else 0)
    P['roda_borracha'] = torno('roda_borracha', [(-2.5, 11.1), (-2.5, 11.55), (-2.2, 11.72), (-1, 11.82), (1, 11.82), (2.2, 11.72), (2.5, 11.55), (2.5, 11.1)],
                               centro=(0, 28, 21.75), seg=576, mat=M['borr'], ond=dente)
    P['roda_aro'] = torno('roda_aro', [(-3.4, 9.9), (-3.4, 11.1), (-3.15, 11.4), (-2.52, 11.45), (-2.52, 11.1), (2.52, 11.1), (2.52, 11.45), (3.15, 11.4), (3.4, 11.1), (3.4, 9.9),
                                                (3.1, 9.45), (1.6, 9.1), (-1.6, 9.1), (-3.1, 9.45)], centro=(0, 28, 21.75), seg=160, mat=M['roda'])
    P['roda_eixo'] = torno('roda_eixo', [(-8.5, 1.9), (-8.5, 2.6), (-4.2, 2.6), (-4, 3.4), (-2.4, 3.9), (2.4, 3.9), (4, 3.4), (4.2, 2.6), (8.5, 2.6), (8.5, 1.9)],
                           centro=(0, 28, 21.75), seg=64, mat=M['roda'])
    for i in range(5):
        a = 2 * np.pi * i / 5 + .5
        s = np.array([(-1.35, 3), (1.35, 3), (.75, 5), (.7, 7), (1.6, 9.6), (-1.6, 9.6), (-.7, 7), (-.75, 5)])
        R = np.c_[s[:, 1] * np.cos(a) - s[:, 0] * np.sin(a) + 28, s[:, 1] * np.sin(a) + s[:, 0] * np.cos(a) + 21.75]
        P[f'roda_raio{i}'] = prisma(f'roda_raio{i}', reamostra(R, .4), -1.2, 1.2, .3, mat=M['roda'], plano='yz')

    # ── USB-C na frente ──
    if um:
        micro_usb(P, M)
    else:
        P['usb_fundo'] = prisma('usb_fundo', ret(0, 6.1, 13.4, 7.6, 2.6), 14, 9.1, .1, [ret(0, 5.7, 9.3, 3.5, 1.7)[::-1]], M['casco'], 'xz')
        P['usb_metal'] = prisma('usb_metal', ret(0, 5.7, 9, 3.2, 1.58), 16, 8.75, .1, [ret(0, 5.7, 8.3, 2.5, 1.24)[::-1]], M['metal'], 'xz')
        P['usb_lingua'] = prisma('usb_lingua', ret(0, 5.7, 6.7, .7, .1), 17, 9.4, .1, mat=M['preto'], plano='xz')
        P['usb_escuro'] = prisma('usb_escuro', ret(0, 5.7, 9.6, 3.8, 1.6), 18, 15.8, .1, mat=M['preto'], plano='xz')

    # ── LED e marcas ──
    P['led'] = painel('led', CASCO, CASCO.de_cima(circ(0, 63.8, .5, 32), 20), raio=.12, parede=.6, off=-.05, malha=.2, mat=M['led'], fechado=False)
    t = np.linspace(np.pi / 2, 3 * np.pi / 2, 60)
    ym = 94.6 if um else 91.9
    arco = np.r_[np.c_[.4 + 6.4 * np.cos(t), ym + 6.4 * np.sin(t)], np.c_[.4 + 3.75 * np.cos(t[::-1]), ym + 3.75 * np.sin(t[::-1])]]
    sete = np.array([(.5, 90.75), (6.15, 90.75), (6.15, 96.5), (3.55, 96.5), (3.55, 93.35), (.5, 93.35)]) + [0, ym - 91.9]
    P['marca'] = junta('marca', [decalque(CASCO, lambda q: CASCO.de_cima(q, 10), k, M['marca']) for k in (arco, sete)])
    lados = [decalque(CASCO, lambda q: CASCO.de_lado(np.c_[50.2 - q[:, 0], 4.35 + q[:, 1]], 1), a, M['lado'], h) for a, h in letras('SUPERLIGHT', 3.15, 27.7)]
    P['marca_lateral'] = junta('marca_lateral', lados)

    base(P, M, um)
    return P


def cantos_abertos(pts, passo):
    """Como cantos(), mas linha aberta (extremos ficam)."""
    a = pts[0]
    f = cantos([(0, a[1], 0)] + list(pts) + [(0, pts[-1][1], 0)], passo)
    i0 = np.argmin(np.hypot(f[:, 0] - 0, f[:, 1] - a[1]))
    f = np.roll(f, -i0, 0)
    fim = np.argmin(np.hypot(f[:, 0] - pts[-1][0], f[:, 1] - pts[-1][1]))
    return f[:fim + 1] if fim > len(f) / 4 else np.roll(f[::-1], 1, 0)[:len(f) - fim + 1]


def suave_aberta(p, voltas):
    p = p.copy()
    for _ in range(voltas):
        p[1:-1] = (p[:-2] + p[1:-1] * 2 + p[2:]) / 4
    return p


def decalque(sup, ergue, k, mat, furos=()):
    f = [(ergue(reamostra(h, .15)), .01, .02) for h in furos]
    return painel('d', sup, ergue(reamostra(k, .15)), f, raio=.01, parede=.02, off=.05, malha=.4, mat=mat, passos=2, fechado=False)


def letras(txt, alt, larg):
    ps = texto(txt, FONTE, alt)
    x0, x1 = min(a[:, 0].min() for a, _ in ps), max(a[:, 0].max() for a, _ in ps)
    # espaçamento entre letras até a largura medida
    cs = sorted(ps, key=lambda q: q[0][:, 0].mean()); extra = (larg - (x1 - x0)) / max(len(cs) - 1, 1)
    return [(a + [i * extra - x0, 0], [h + [i * extra - x0, 0] for h in hs]) for i, (a, hs) in enumerate(cs)]


def junta(nome, objs):
    for o in bpy.context.selected_objects:
        o.select_set(False)
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    bpy.ops.object.join()
    objs[0].name = nome
    return objs[0]


# recorte da frente do Superlight 1: miolo alto e abas baixas dos lados
USB1 = [(-6.6, 10.05, 1.3), (6.6, 10.05, 1.3), (6.7, 6.9, 1.2), (9.3, 5.3, 2), (14.2, 3.7, .8), (13.6, 2.35, .3), (-13.6, 2.35, .3), (-14.2, 3.7, .8), (-9.3, 5.3, 2), (-6.7, 6.9, 1.2)]


def micro_usb(P, M):
    """Fundo do recorte e conector micro-USB (a posição exata do conector não aparece nas fotos: estimada)."""
    P['usb_abas'] = prisma('usb_abas', reamostra(ret(0, 6, 30, 9.6, .5), .4), 17, 11.2, .1, [reamostra(ret(0, 6.4, 13, 8, .8), .3)[::-1]], M['casco'], 'xz')
    k = [(-3.75, 7.35, .5), (3.75, 7.35, .5), (3.75, 6.1, .5), (2.8, 4.7, .5), (-2.8, 4.7, .5), (-3.75, 6.1, .5)]
    q = lambda d: np.array(Polygon(cantos(k, .12)).buffer(d).exterior.coords)[:-1]
    P['usb_fundo'] = prisma('usb_fundo', ret(0, 6.4, 13.4, 8.4, .5), 19, 14, .1, [q(.12)[::-1]], M['casco'], 'xz')
    P['usb_metal'] = prisma('usb_metal', q(0), 19, 13.8, .08, [q(-.35)[::-1]], M['metal'], 'xz')
    P['usb_lingua'] = prisma('usb_lingua', ret(0, 6.45, 4.6, .6, .1), 19, 14.4, .1, mat=M['preto'], plano='xz')
    P['usb_escuro'] = prisma('usb_escuro', ret(0, 6.2, 9, 4, .6), 20, 18.2, .1, mat=M['preto'], plano='xz')


def base(P, M, um=False):
    """Fundo preto: saia côncava, chapa com nichos, pés de PTFE, sensor, chave e tampa."""
    n = 720
    g = np.linspace(0, 360, n, endpoint=False)
    s, c = np.sin(np.radians(g)), np.cos(np.radians(g))
    a = np.abs((g + 180) % 360 - 180)
    rb = RB(g) - .28
    y = 65 - rb * c
    ins = np.interp(a, [0, 25, 45, 90, 130, 180], [1.4, 1.9, 2.2, 2.3, 3.4, 4.6])
    zs = ZS(y)
    V, F = [], []
    ks = np.linspace(0, 1, 12)
    for k in np.r_[-.25, ks]:
        r = rb - ins * (1 - (1 - max(k, 0)) ** 1.6)
        z = zs + (.75 - zs) * k if k >= 0 else zs + .9
        V.append(np.c_[r * s, 65 - r * c, z])
    for i in range(len(V) - 1):
        for j in range(n):
            q = (j + 1) % n
            F.append((i * n + j, (i + 1) * n + j, (i + 1) * n + q, i * n + q))
    P['base_saia'] = objeto('base_saia', np.vstack(V), F, None, M['base'])
    esp = lambda pts: np.asarray(pts, float) * [-1, 1]                         # visto de baixo → x real
    meia = fio([(0, 12.85), (8, 13.35), (14, 14.8), (19, 17.7), (22.6, 22.2), (24.4, 27.5), (25, 34)])
    pf = np.vstack([meia[::-1] * [-1, 1], meia[1:]])
    pf = cantos([tuple(q) for q in pf] + [(25, 40.5, 2.6), (-25, 40.5, 2.6)], .35)
    ane, ani = ret(0, 57.3, 16.3, 18.8, 8.1), ret(0, 57.3, 9.9, 13, 4.9)
    ext = fio([(25.6, 80), (25.45, 88), (24, 97.5), (20.8, 105.5), (15.5, 112.4), (8.3, 117.2), (0, 118.9), (-8.3, 117.2), (-15.5, 112.4), (-20.8, 105.5), (-24, 97.5), (-25.45, 88), (-25.6, 80)])
    itn = fio([(-19.2, 80), (-19, 88), (-17.6, 96.6), (-14.5, 103.8), (-10.2, 108.7), (-5.2, 111.5), (0, 112.35), (5.2, 111.5), (10.2, 108.7), (14.5, 103.8), (17.6, 96.6), (19, 88), (19.2, 80)])
    capa = lambda x: np.array([(x + 3.2 * np.cos(t), 80 - 3.2 * np.sin(t)) for t in np.linspace(np.pi, 0, 24)])[1:-1]
    U = reamostra(np.vstack([ext, capa(-22.4), itn, capa(22.4)]), .4)
    if um:                                             # pé traseiro mais largo, que abraça a tampa redonda
        o_ = Polygon(np.vstack([ext, [(-25.6, 78), (25.6, 78)]])).buffer(0).difference(Polygon(circ(0, 93.4, 18.6, 200))).intersection(unary_union([Polygon([(-40, 86), (40, 86), (40, 130), (-40, 130)])] + [Polygon(circ(x, 85.6, 4.55, 64)) for x in (-20.9, 20.9)]))
        U = reamostra(np.array(o_.buffer(-2).buffer(2).exterior.coords)[:-1], .4)
    fol = lambda k, d: np.array(Polygon(k).buffer(d).exterior.coords)[:-1]
    chave = ret(17.3, 57.2, 7.6, 9.4, 3.75)
    disco = circ(0, 93.4, 17.3, 160)
    planta = np.c_[(rb - ins) * s, 65 - (rb - ins) * c]
    sens = ret(0, 57.3, 8.9, 12, 4.4)
    P['base'] = prisma('base', planta, 2.1, .7, .45, [esp(fol(pf, .7)), esp(fol(ane, .7)), esp(fol(U, .7)), esp(chave), esp(disco)], M['base'])
    P['base_piso'] = prisma('base_piso', planta * .985 + [0, .97], 2.6, 1.15, .1, [esp(chave), esp(sens)], M['base'])
    # degrau fino em volta de cada pé
    for i, k in enumerate((pf, ane, U)):
        P[f'pe_{i}'] = prisma(f'pe_{i}', esp(k), 1.15, .02, .22, [esp(ani)] if i == 1 else [], M['ptfe'])
    P['tampa'] = prisma('tampa', esp(circ(0, 93.4, 17.02, 160)), 1.15, .72, .25, [esp(circ(x, 107, .78, 32)) for x in (-2.35, 0, 2.35)], M['base'])
    P['pinos'] = junta('pinos', [prisma('p', esp(circ(x, 107, .62, 28)), 1.15, .85, .15, mat=M['base']) for x in (-2.35, 0, 2.35)])
    # sensor
    P['sensor'] = prisma('sensor', esp(ret(0, 57.3, 9, 12.2, 4.4)), 5, 3, .1, [esp(ret(0, 58.4, 4.4, 4.8, 1.6)), esp(ret(0, 54.6, 3.2, 1.9, .8))], M['grav'])
    P['sensor_lente'] = torno('sensor_lente', [(3.1, .001), (3.2, 1.1), (3.6, 1.9), (4.6, 2.3), (5, 2.3), (5, .001)], 'z', (0, 58.4, 0), 48, M['lente'])
    P['sensor_luz'] = prisma('sensor_luz', esp(ret(0, 54.6, 3.4, 2.1, .8)), 5, 3.9, .1, mat=M['lente'])
    # chave liga/desliga
    P['chave_fundo'] = prisma('chave_fundo', esp(ret(17.3, 57.2, 7.8, 9.6, 3.8)), 3, 2, .1, mat=M['azul'])
    grade = []
    for ix in range(-4, 5):
        for iy in range(-4, 5):
            if np.hypot(ix * .72, iy * .72) < 2.75:
                grade.append(prisma('q', esp(ret(17.3 + ix * .72, 55.9 + iy * .72, .5, .5)), 1.3, 1.02, .14, mat=M['base'], passos=2))
    P['chave'] = junta('chave', [prisma('c', esp(circ(17.3, 55.9, 3.35, 64)), 2, 1.28, .2, mat=M['base'])] + grade)
    # gravações (de baixo, espelhadas)
    zc = lambda k, h, z, m: prisma('g', esp(k), z + .1, z, .0, [esp(x) for x in h], m, passos=2)
    t = np.linspace(np.pi / 2, 3 * np.pi / 2, 70)
    arco = np.r_[np.c_[8.05 * np.cos(t), 93.4 + 8.05 * np.sin(t)], np.c_[4.7 * np.cos(t[::-1]), 93.4 + 4.7 * np.sin(t[::-1])]]
    sete = np.array([(.1, 91.95), (7.25, 91.95), (7.25, 99.2), (3.9, 99.2), (3.9, 95.3), (.1, 95.3)])
    P['marca_tampa'] = junta('marca_tampa', [zc(arco, [], .705, M['grav']), zc(sete, [], .705, M['grav'])])
    if um:                                             # texto deitado, lido de baixo para cima
        gira = lambda k, x: np.c_[x - k[:, 1], 63.2 - k[:, 0]]
        tx = [zc(gira(a, -16.7), [gira(h, -16.7) for h in hs], .685, M['grav']) for a, hs in letras('PRO', 4.2, 11.4)]
        tx += [zc(gira(a, -14), [gira(h, -14) for h in hs], .685, M['grav']) for a, hs in letras('SUPERLIGHT', 1.45, 11.4)]
    else:
        tx = [zc(a * [1, -1] + [-22.4, 57.9], [h * [1, -1] + [-22.4, 57.9] for h in hs], .685, M['grav']) for a, hs in letras('PRO', 4.05, 11)]
        tx += [zc(a * [1, -1] + [-22.4, 60.1], [h * [1, -1] + [-22.4, 60.1] for h in hs], .685, M['grav']) for a, hs in letras('SUPERLIGHT', 1.3, 11)]
    P['marca_base'] = junta('marca_base', tx)


if __name__ == '__main__':
    import sys
    from previas import principal
    principal('superlight2', monta, sys.argv[1:])
