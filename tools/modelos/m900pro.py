"""Delux M900 Pro – 126,6 × 69 × 41,8 mm (medidas oficiais). Mesma carcaça no PRO, PRO+, 8K e Ultra.

Mouse para destros: cada lado tem contorno próprio, medido na foto oficial de cima; a lateral
esquerda vem da foto oficial de lado. A costura das teclas aparece nas duas e dá a curvatura.
O fundo vem do material oficial da traseira para o sensor; dali para a frente é estimado.
"""
import numpy as np
from nucleo import *
from superlight2 import suave_aberta, decalque, letras, junta, anel_z

CORES = {
    'preto': dict(casco='#1b1c1e', botao='#121315', borr='#17181a', aro='#26282b', marca='#85898f', base='#161719', guia='#3a3d41'),
    'branco': dict(casco='#e9e9e8', botao='#e6e6e6', borr='#202123', aro='#f0f0ef', marca='#83868a', base='#17181a', guia='#a5a8ab'),
    'fogo': dict(casco='#8c0c0e', botao='#820b0d', borr='#17181a', aro='#1d1e20', marca='#8b8d90', base='#17181a', guia='#d9dadb'),
}

T = curva([(-3, 11.6), (0, 13.6), (1.3, 14.45), (2, 15), (3, 15.7), (4, 16.6), (5, 17.3), (6, 18), (8, 19.4), (10, 20.8), (12, 22), (15, 23.9), (20, 26.9), (25, 29.7), (30, 32.2), (35, 34.6),
           (40, 36.5), (45, 38.2), (50, 39.65), (55, 40.75), (60, 41.45), (65, 41.8), (70, 41.4), (75, 40.65), (80, 39.5), (85, 38), (90, 36.05), (95, 33.7), (100, 31), (105, 27.7), (110, 24),
           (114, 20.6), (118, 16.6), (121, 13.3), (123, 10.9), (125, 8.3), (126, 6.8), (126.6, 5.6)])
Z0 = curva([(0, 11.9), (3, 12.4), (8, 15), (11.8, 16.9), (20, 16.6), (40, 16.3), (55, 15), (70, 12), (85, 9), (100, 7.3), (115, 6.1), (126.6, 5.1)])      # altura da maior largura, por lado
Z0_D = curva([(0, 11.9), (3, 12.4), (8, 15), (11.8, 16.9), (20, 16), (40, 14), (55, 11.5), (70, 9), (85, 7.6), (100, 6.9), (115, 6.1), (126.6, 5.1)])
ZS = curva([(0, 3.7), (90, 3.75), (110, 3.95), (126.6, 4.4)])
PE_E = curva([(11.8, 6.2), (15, 6.2), (26, 5.9), (40, 5), (55, 3.8), (70, 2.75), (90, 2.2), (110, 2.08), (126.6, 2.05)])       # lado do polegar: quase reto até a tecla
PE_D = curva([(11.8, 4), (15, 3.9), (26, 3.4), (40, 2.9), (55, 2.5), (70, 2.2), (90, 2.05), (110, 2.03), (126.6, 2.03)])

ESQ = [(32.2, 14), (32.3, 16), (31.9, 20), (31.4, 24), (31, 28), (30.5, 32), (30.25, 36), (30.05, 42), (29.95, 50), (30.05, 58), (30.4, 65), (31, 70), (31.95, 75), (32.95, 80), (33.7, 85),
       (34.35, 90), (34.6, 95), (34.35, 100), (33.35, 105), (32.35, 108), (30.9, 111), (28.95, 114), (27.4, 116), (25.4, 118), (22.8, 120), (19.5, 122), (15.2, 124), (10.9, 125.4), (7, 126.2), (0, 126.6)]
DIR = [(30.95, 14), (31, 16), (31.2, 20), (31.2, 28), (31.25, 36), (31.55, 42), (31.95, 50), (32.7, 58), (33.55, 65), (34.05, 70), (34.45, 75), (34.65, 80), (34.6, 85), (34.3, 90), (33.5, 95),
       (32.15, 100), (30.15, 105), (28.6, 108), (26.8, 111), (24.6, 114), (22.9, 116), (20.8, 118), (18.2, 120), (15.2, 122), (11.4, 124), (7.9, 125.4), (5, 126.2), (0, 126.6)]
QUEIXO = [(0, 2.5), (6, 2.35), (10.5, 2.75), (15, 3.9), (20, 5.6), (24, 7.5), (27.3, 9.6), (29.6, 11.7)]


def polar2(esq, dir_, vivo=False):
    """Contorno com um lado diferente do outro: x negativo = esquerda."""
    d = {}
    for s, pts in ((-1, esq), (1, dir_)):
        for x, y in pts:
            d[round(np.degrees(np.arctan2(s * x, 65 - y)) % 360, 3)] = np.hypot(x, y - 65)
    a = np.array(sorted(d.items()), float)
    if not vivo:
        return polar(a)
    a = np.vstack([a[-3:] - [360, 0], a, a[:3] + [360, 0]])
    f = PchipInterpolator(a[:, 0], a[:, 1])
    return lambda g: f(np.mod(g, 360))


RA = polar2(QUEIXO[:-1] + [(30.5, 11.7)] + ESQ, QUEIXO + DIR, True)
_rec = curva([(0, 0), (14, 3.6), (22, 3.7), (32, 3), (50, 2.4), (70, 1.6), (90, .75), (110, .35), (126.6, .3)])               # quanto a divisa com a base entra
_bf = [(0, 8.3), (8, 8.6), (13.5, 9.8), (18, 11.9), (22.3, 15.4)]
QE, QD = 29.78, 29.05                                           # ângulo da quina viva da frente, em cada lado
RB = polar2(_bf + [(26.05, 19.5)] + [(x - _rec(y), y) for x, y in ESQ if y >= 24], _bf + [(25.3, 19.5)] + [(x - .75 * _rec(y), y) for x, y in DIR if y >= 24], True)


def alt(x, y):
    return np.where(x < 0, Z0(y), Z0_D(y))


class Destro(Corpo):
    """Corpo com largura e curvatura próprias de cada lado."""

    def __init__(s):
        super().__init__(T, Z0, ZS, None, RA, RB, 11.8, 126.6, (24, 36), 1.5)
        s.lado = {}
        for k, pts in ((-1, ESQ), (1, DIR)):
            g = np.degrees(np.arctan2(k * pts[0][0], 65 - 11.6)) + np.linspace(0, 1, 900) * (k * 180 - np.degrees(np.arctan2(k * pts[0][0], 65 - 11.6)))
            y, x = 65 - RA(g) * np.cos(np.radians(g)), np.abs(RA(g) * np.sin(np.radians(g)))
            o = np.argsort(y)
            s.lado[k] = (y[o], x[o])

    def larg(s, x, y):
        return np.where(x < 0, np.interp(y, *s.lado[-1]), np.interp(y, *s.lado[1]))

    def __call__(s, P):
        x, y, z = P.T
        z0, zs = alt(x, y), ZS(y)
        g = np.degrees(np.arctan2(x, 65 - y))
        k = np.clip((z0 - z) / (z0 - zs), 0, 1.15)
        f = np.clip((np.abs(g) - s.quina[0]) / (s.quina[1] - s.quina[0]), 0, 1)
        e = k ** (1.02 + (s.cl - 1.02) * f * f * (3 - 2 * f))
        baixo = np.hypot(x, y - 65) / (RA(g) + (RB(g) - RA(g)) * e) - 1
        # lado do polegar côncavo
        baixo = baixo + np.where(x < 0, .9, .35) / 30 * np.exp(-((y - 52) / 24) ** 2 - ((z - 15) / 7) ** 2)
        alto = s.topo(P, s.larg(x, y), z0, np.where(x < 0, PE_E(y), PE_D(y))) + np.maximum(y - s.fim, 0)
        alto = alto + np.where(x < 0, .9, .35) / 30 * np.exp(-((y - 52) / 24) ** 2 - ((z - 15) / 7) ** 2)
        return np.where((y >= s.y0) & (z > z0), alto, baixo)


corpo = Destro()
_we = curva([(-3, 33), (12, 33), (20, float(corpo.larg(-1, 20)))])
_wd = curva([(-3, 32), (12, 32), (20, float(corpo.larg(1, 20)))])
_zv = curva([(-3, 3), (0, 4.5), (6, 8.5), (12, 13), (20, float(Z0(20)))])
_zd = curva([(-3, 3), (0, 4.5), (6, 8.5), (12, 13), (20, float(Z0_D(20)))])

CX, CY = 4.55, 46.6                                             # canal central: meia largura e fim


def _degrau(d, larg):
    return np.clip(1 - np.maximum(d, 0) / larg, 0, 1)


def teclas(P):
    x, y = P[:, 0], P[:, 1]
    a = np.abs(x)
    fr = y < 20
    # covas dos dedos, chanfro em volta do canal e rebaixo antes do recorte de trás
    cova = 1. * np.exp(-((a - 17) / 7) ** 2) * np.clip((52 - y) / 34, 0, 1) * np.clip((y + 6) / 12, 0, 1)
    fora = np.hypot(np.maximum(a - CX, 0), np.maximum(y - CY, 0))
    chanfro = 1.15 * _degrau(fora, 2.3)
    nt = np.hypot(np.maximum(a - 6.6, 0), np.maximum(57 - y, 0))
    rebaixo = .75 * _degrau(nt, 2.3)
    Q = P + np.c_[np.zeros(len(P)), np.zeros(len(P)), cova + np.maximum(chanfro, rebaixo)]
    w = np.where(fr, np.where(x < 0, _we(y), _wd(y)), corpo.larg(x, y))
    return corpo.topo(Q, w, np.where(fr, np.where(x < 0, _zv(y), _zd(y)), alt(x, y)), np.where(x < 0, PE_E(np.maximum(y, 11.8)), PE_D(np.maximum(y, 11.8))))


C0 = (0, 62, 9)
CASCO, TECLAS = Superficie(corpo, C0), Superficie(teclas, (0, 45, 7), (1, .7, 1))
CASCO.h, TECLAS.h = .15, .06
MIOLO = Superficie(lambda P: np.maximum(corpo(P) + .08, teclas(P) + .11), C0)

COST = {-1: curva([(12.6, 31.75), (16, 31.2), (20, 30.4), (26, 29.1), (33, 27.9), (40, 26.95), (49, 26), (57, 25.5)]),       # costura das teclas vista de cima
        1: curva([(12.2, 30.2), (16, 29.75), (20, 29.4), (26, 28.95), (32, 28.6), (40, 28.15), (50, 27.8), (57, 27.75)])}
FRENTE = {-1: [(31.6, 12.4), (31, 11.2), (29.7, 9.9), (27.2, 7.9), (24.2, 6.1), (22, 5), (19.5, 4), (16.6, 3), (13.2, 2), (9.2, .95), (6.4, .2), (4.85, -.1)],
          1: [(30.1, 12), (29.7, 10.9), (28.8, 9.7), (27.2, 8), (24.6, 6), (22.6, 5), (20.2, 4), (17.3, 3), (14, 2), (10, .95), (7, .2), (4.85, -.1)]}


def costura(s, f=0., passo=.4):
    """Linha entre tecla e casco, do canto da frente ao recorte de trás. f: folga para fora."""
    y = np.arange(12.6 if s < 0 else 12.2, 56, passo)
    a = np.c_[COST[s](y) + f, y]
    b = cantos([(0, 20), (COST[s](56.) + f, 20), (COST[s](57.) + f, 61 + f, 4.7), (8 + f * .3, 61 + f, .35), (7 + f * .3, 58.2 + f, 1.5), (5.4, 57 + f, 1.1), (0, 57 + f)], .3)
    i = np.argmin(np.hypot(b[:, 0] - a[-1, 0], b[:, 1] - 56.3)); j = np.argmin(np.hypot(b[:, 0], b[:, 1] - 57 - f))
    b = np.roll(b, -i, 0); j = (j - i) % len(b)
    return np.vstack([a, b[:j]])


LATERAL = [cantos([(36.2, 26.9, 1.2), (38.2, 29.1, 1.6), (44, 31.05), (50, 32.4), (56.3, 33.1, 1), (56.3, 26.1, 1), (50.5, 25.35), (45.5, 23.9), (41, 22, 1.4)], .25),
           cantos([(58.3, 33.1, 1), (65, 32.85), (72, 31.9), (78.9, 30.3, 1.3), (74.6, 24.35, 1.5), (67.5, 25.9), (58.3, 26.35, 1)], .25)]


def monta(cor='preto'):
    c = CORES[cor]
    P = {}
    M = dict(casco=material('uv_fosco', c['casco'], .44, grao=.07, escala=300), botao=material('botao_lateral', c['botao'], .3), preto=material('interno', '#060607', .6),
             base=material('base', c['base'], .55, grao=.6, escala=140), borr=material('borracha', c['borr'], .62), aro=material('aro', c['aro'], .34), marca=material('marca', c['marca'], .32, .45),
             ptfe=material('ptfe', '#e4e8ec' if cor != 'preto' else '#25272a', .38, sub=.15), grav=material('gravado', '#08090a' if cor == 'preto' else '#9a9da1', .4), lente=material('lente', '#0b0d12', .04, verniz=1),
             vidro=material('sensor_vidro', '#3a4048', .08, verniz=1), metal=material('metal', '#b9bdc2', .25, 1.), ouro=material('contato', '#c9a24a', .25, 1.), usb=material('usb_bloco', '#0f1012', .4), guia=material('guia', c['guia'], .3))
    rasga = np.array([1, 1])

    # quinas do chanfro do canal e do rebaixo de trás
    v = np.linspace(0, np.pi / 2, 14)
    vincos = [reamostra(np.vstack([[(CX + 2.3, .5)], np.c_[CX + 2.3 * np.cos(v), CY + 2.3 * np.sin(v)], [(.3, CY + 2.3)]]), .35, False),
              reamostra(np.vstack([[(.3, 54.7)], np.c_[6.6 + 2.3 * np.sin(v), 57 - 2.3 * np.cos(v)], [(8.9, 60.8)]]), .35, False)]

    # ── teclas: contorno em planta, da frente ao recorte de trás ──
    for nome, s in (('tecla_direita', 1), ('tecla_esquerda', -1)):
        fr = fio(FRENTE[s], .3)
        ab = costura(s)
        meio = np.array([(.17, 57.), (.17, CY + .25), (3.2, CY + .25)])
        canal = cantos([(-9, CY + .25), (CX + .3, CY + .25, 1.7), (CX + .3, -9)], .25)
        i = np.argmin(np.hypot(canal[:, 0] - 2.6, canal[:, 1] - CY - .25)); canal = np.roll(canal, -i, 0)
        canal = canal[:np.argmin(np.hypot(canal[:, 0] - CX - .3, canal[:, 1] - .4))]
        if len(canal) < 20:                                    # sentido contrário
            canal = np.roll(canal, 0, 0)
        ct = reamostra(np.vstack([ab[ab[:, 0] > .3], [(.17, 57.)], reamostra(np.array([(.17, 56.6), (.17, CY + .5)]), .3, False), [(.3, CY + .25)], canal, fr[::-1]]), .28)
        ct = suave(ct, 1, 1)
        C = TECLAS.de_cima(ct * [s, 1])
        na = np.clip((13.4 - C[:, 1]) / 1.4, 0, 1) * np.where(np.abs(C[:, 0]) > CX + .5, 1, np.clip((2.5 - C[:, 1]) / 2, 0, 1))
        na = suave(na, 3, 2)
        ax = np.abs(C[:, 0])                                   # quinas vivas: raio menor nas pontas
        r = suave(.3 + .5 * na * np.clip((ax - CX - 1.6) / 2.5, 0, 1) * np.clip((28.6 - ax) / 2.5, 0, 1), 2)
        P[nome] = painel(nome, TECLAS, C, raio=r, parede=1.6 + na * (1 - .85 * _degrau(np.abs(C[:, 0]) - CX, 2.6)), desce=.8 * na, malha=.7, mat=M['casco'], linhas=[TECLAS.de_cima(l * [s, 1]) for l in vincos])

    # ── canal: ponte da frente e plaqueta da luz ──
    faixa = lambda y0, y1, r0, r1: cantos([(-CX, y0, r0), (CX, y0, r0), (CX, y1, r1), (-CX, y1, r1)], .25)
    pt = TECLAS.de_cima(faixa(1.0, 13.3, .3, .4))
    b = suave(np.clip((2 - pt[:, 1]) / .8, 0, 1), 2, 2)
    P['ponte'] = painel('ponte', TECLAS, pt, raio=.25 + .5 * b, parede=2 + .9 * b, desce=.9 * b, off=-.12, malha=.6, mat=M['casco'], passos=4)
    luz = ret(0, 41, 1.15, 3.4, .55)
    P['placa_luz'] = painel('placa_luz', TECLAS, TECLAS.de_cima(faixa(33.2, CY - .05, .4, 1.4)), [(TECLAS.de_cima(luz, 20), .08, .7)], raio=.28, parede=1.6, off=-.12, malha=.6, mat=M['casco'], passos=4)
    P['guia_luz'] = painel('guia_luz', TECLAS, TECLAS.de_cima(ret(0, 41, 1, 3.25, .5), 20), raio=.1, parede=.6, off=-.2, malha=.3, mat=M['guia'], fechado=False, passos=3)

    # ── casco: abertura das teclas, botões, USB ──
    g_ = .34
    lados = {}
    for s in (1, -1):
        q = costura(s, g_)
        q[:, 0] = np.where(q[:, 1] < 56, np.minimum(q[:, 0], .982 * corpo.larg(np.full(len(q), float(s)), q[:, 1])), q[:, 0])
        a = CASCO.de_cima(q * [s, 1], 17.5)
        y0 = 12.6 if s < 0 else 12.2
        z1 = a[0, 2]
        desce = CASCO.de_lado(np.c_[np.full(9, y0 - .12), np.linspace(17.4, z1 - .4, 9)], s)[::-1]
        lim = 29.4
        x = np.linspace(lim, 0, 90)
        gg = np.degrees(np.arctan2(s * x, 65 - np.interp(x, [k[0] for k in QUEIXO], [k[1] for k in QUEIXO])))
        yq = 65 - RA(gg) * np.cos(np.radians(gg))
        zq = np.interp(yq, [2.4, 3.9, 7.5, 11.7], [11.7, 12.6, 14.9, 16.6])
        k = CASCO.ergue(CASCO.plano(np.c_[RA(gg) * np.sin(np.radians(gg)), yq, zq]))
        lados[s] = suave_aberta(reamostra(np.vstack([a[::-1], desce, k]), .35, False), 6)
    BOCA = np.vstack([lados[1], lados[-1][::-1][1:-1]])
    BOCA = CASCO.ergue(CASCO.plano(BOCA))
    fora = CASCO.ergue(CASCO.plano(anel_z(RB, ZS, 1080)))
    frente = lambda k: CASCO.raio(np.c_[k[:, 0], np.full(len(k), 30.), k[:, 1]], np.repeat([[0, -1., 0]], len(k), 0), 0, 40)
    furos = [(BOCA, .16, 1.5)] + [(CASCO.de_lado(k, -1), .25, 1.5) for k in LATERAL]
    furos += [(frente(cantos([(-5.9, 10.9, 1.7), (5.9, 10.9, 1.7), (5.9, 4.5, 1.2), (-5.9, 4.5, 1.2)], .25)), .3, 5), (CASCO.de_lado(ret(23.4, 8.2, 2.3, .85, .4), -1), .08, 1)]
    z = np.linspace(4.2, 16.6, 34)
    quina = [CASCO.raio(np.c_[np.zeros(34), np.full(34, 65.), z], np.repeat([[np.sin(np.radians(a)), -np.cos(np.radians(a)), 0]], 34, 0)) for a in (-QE, QD)]
    P['casco'] = painel('casco', CASCO, fora, furos, raio=.22, parede=1.3, malha=.8, mat=M['casco'], linhas=quina)

    # ── botões laterais ──
    for nome, k in zip(('botao_frente', 'botao_tras'), LATERAL):
        b = np.array(Polygon(k).buffer(-.38).exterior.coords)[:-1]
        P[nome] = painel(nome, CASCO, CASCO.de_lado(reamostra(b, .25), -1), raio=.8, parede=2.2, off=1.05, malha=.55, mat=M['botao'], passos=6)

    # ── miolo escuro ──
    fu = ret(0, 7.4, 11, 7, 1); fu = np.c_[fu[:, 0], np.full(len(fu), 30.), fu[:, 1]]
    mf = MIOLO.ergue(MIOLO.plano(anel_z(lambda g: RB(g) - 2.2, lambda y: ZS(y) + .4)))
    P['miolo'] = painel('miolo', MIOLO, mf, [(MIOLO.de_cima(ret(0, 23, 8.8, 21, 1.5)), .1, 9), (MIOLO.raio(fu, np.repeat([[0, -1., 0]], len(fu), 0), 0, 40), .1, 1)], raio=.1, parede=1, malha=1.6, mat=M['preto'], fechado=False)

    # ── roda ──
    cen = (0, 23.9, 19.3)
    rib = lambda a, i: (-.3 * (np.cos(a * 80) < -.3) if 2 <= i <= 7 else 0)
    P['roda_borracha'] = torno('roda_borracha', [(-2.8, 10), (-2.8, 10.8), (-2.55, 11.15), (-2.1, 11.36), (-1, 11.4), (1, 11.4), (2.1, 11.36), (2.55, 11.15), (2.8, 10.8), (2.8, 10)], centro=cen, seg=560, mat=M['borr'], ond=rib)
    P['roda_aro'] = torno('roda_aro', [(-3.85, 9.2), (-3.85, 10.5), (-3.6, 10.95), (-2.85, 11.1), (-2.8, 10.8), (-2.8, 10.1), (2.8, 10.1), (2.8, 10.8), (2.85, 11.1), (3.6, 10.95), (3.85, 10.5), (3.85, 9.2), (3.4, 8.8), (-3.4, 8.8)],
                               centro=cen, seg=160, mat=M['aro'])
    P['roda_disco'] = torno('roda_disco', [(-8.5, 1.2), (-8.5, 2), (-3, 2.2), (-2.6, 8.9), (2.6, 8.9), (3, 2.2), (8.5, 2), (8.5, 1.2)], centro=cen, seg=96, mat=M['preto'])

    # ── USB-C recuado ──
    P['usb_bloco'] = prisma('usb_bloco', ret(0, 7.6, 12.6, 7.4, 1.6), 17, 8.1, .3, [ret(0, 7.4, 9.3, 3.5, 1.7)[::-1]], M['usb'], 'xz')
    P['usb_metal'] = prisma('usb_metal', ret(0, 7.4, 9, 3.2, 1.58), 17, 6.7, .1, [ret(0, 7.4, 8.3, 2.5, 1.24)[::-1]], M['metal'], 'xz')
    P['usb_lingua'] = prisma('usb_lingua', ret(0, 7.4, 6.7, .7, .1), 17, 7.4, .1, mat=M['preto'], plano='xz')
    P['usb_escuro'] = prisma('usb_escuro', ret(0, 7.4, 12, 7, .4), 19, 15.5, .1, mat=M['preto'], plano='xz')

    # ── símbolo ──
    X = [[(297, 1238), (302, 1235), (384, 1277), (384, 1282), (342, 1282)], [(505, 1236), (511, 1241), (440, 1313), (400, 1313), (301, 1370), (296, 1365), (368, 1293), (408, 1292)],
         [(421, 1326), (465, 1324), (511, 1365), (506, 1370), (421, 1329)]]
    mm = lambda k: (np.array(k, float) / 3 + [190 - 334.4, -2]) * .2468
    P['marca'] = junta('marca', [decalque(CASCO, lambda q: CASCO.de_cima(q, 9), mm(k), M['marca']) for k in X])
    base(P, M)
    return P


def base(P, M):
    esp = lambda q: np.asarray(q, float) * [-1, 1]                                     # visto de baixo → x real
    n = 1080
    g = np.linspace(0, 360, n, endpoint=False)
    s, c = np.sin(np.radians(g)), np.cos(np.radians(g))
    a = np.abs((g + 180) % 360 - 180)
    rb = RB(g) - .15
    zs = ZS(65 - rb * c)
    ins = np.interp(a, [0, 30, 60, 100, 140, 180], [2.5, 2.4, 2.1, 2.2, 3.6, 5.2])
    V, F = [], []
    for k in np.r_[-.25, np.linspace(0, 1, 12)]:
        q = max(k, 0)
        r = rb - ins * (1 - (1 - q) ** np.interp(a, [0, 40, 80], [1.05, 1.3, 1.7]))
        V.append(np.c_[r * s, 65 - r * c, zs + (.75 - zs) * k if k >= 0 else zs + .9])
    for i in range(len(V) - 1):
        for j in range(n):
            q = (j + 1) % n
            F.append((i * n + j, (i + 1) * n + j, (i + 1) * n + q, i * n + q))
    P['base_saia'] = objeto('base_saia', np.vstack(V), F, None, M['base']); arestas(P['base_saia'], 20)
    planta = np.c_[(rb - ins) * s, 65 - (rb - ins) * c]
    fol = lambda k, d: np.array(Polygon(k).buffer(d).exterior.coords)[:-1]
    # pés: frente (posição pela foto lateral), anel do sensor, dois atrás
    m = fio([(0, 13), (8, 13.5), (14, 15), (19, 17.6), (22.6, 21.4)])
    pf = cantos([tuple(q) for q in np.vstack([m[::-1] * [-1, 1], m[1:]])] + [(23.8, 28.6, 2.2), (15, 26.4), (0, 25.4), (-15, 26.4), (-23.8, 28.6, 2.2)], .35)
    pt = cantos([(14.6, 85.9, 1), (22, 83.6), (27, 82.3, 1.8), (29.3, 86, 2), (28.4, 94), (26, 101), (22, 108), (17.9, 112.6), (14.6, 113.8, 1.4)], .35)
    ane, ani = ret(0, 58.3, 19.4, 15, 3.4), ret(0, 58.3, 14.2, 10.2, 2)
    canal = cantos([(-12.6, 34, 1.2), (12.6, 34, 1.2), (12.6, 117.4, 1.2), (-12.6, 117.4, 1.2)], .4)
    pes = [pf, pt, pt * [-1, 1], ane]
    cont = [circ(x, 85.6, 2.45, 48) for x in (-3.5, 3.5)]
    dpi, chave = circ(-6.2, 42.5, 2.9, 64), ret(5.6, 42.5, 8.4, 4.6, 2.2)
    P['base'] = prisma('base', planta, 2.4, .7, .35, [esp(fol(k, .55)) for k in pes[:3]] + [esp(canal)], M['base'])
    tampa = ret(0, 106.1, 21.6, 18.8, .9); dedo = np.array([(4.1 * np.cos(t), 97 - 3 * np.sin(t)) for t in np.linspace(0, np.pi, 30)])
    P['base_canal'] = prisma('base_canal', esp(fol(canal, -.12)), 2.6, 1.02, .15, [esp(k) for k in cont] + [esp(fol(tampa, .25)), esp(dpi), esp(chave), esp(fol(ani, -.6))], M['base'])
    P['base_piso'] = prisma('base_piso', planta * .97 + [0, 1.95], 3, 1.3, .1, [esp(fol(canal, -.5))], M['base'])
    P['base_fundo'] = prisma('base_fundo', esp(fol(canal, 1)), 3.6, 2.5, .1, [esp(fol(ani, -.6))], M['preto'])
    for i, k in enumerate(pes):
        P[f'pe_{i}'] = prisma(f'pe_{i}', esp(k), 1.35, .02, .22, [esp(ani)] if i == 3 else [], M['ptfe'])
    # tampa do receptor com a pega
    P['tampa'] = prisma('tampa', esp(tampa), 2.6, 1.08, .25, [esp(ret(0, 99, 16.2, 1, .45))], M['base'])
    P['tampa_pega'] = prisma('tampa_pega', esp(dedo), 1.6, .98, .1, mat=M['preto'])
    P['contatos'] = junta('contatos', [prisma('c', esp(circ(x, 85.6, 1.55, 40)), 2.6, 1.5, .25, mat=M['ouro']) for x in (-3.5, 3.5)])
    P['botao_dpi'] = prisma('botao_dpi', esp(circ(-6.2, 42.5, 2.6, 64)), 2.6, .92, .35, mat=M['base'])
    P['chave_fundo'] = prisma('chave_fundo', esp(ret(5.6, 42.5, 8.6, 4.8, 2.2)), 3, 2.1, .1, mat=M['preto'])
    P['chave'] = junta('chave', [prisma('c', esp(ret(4.1, 42.5, 4.4, 3.7, 1.7)), 2.4, 1.35, .3, mat=M['base'])] + [prisma('c', esp(ret(4.1 + d, 42.5, .5, 2.2, .1)), 1.6, 1.12, .15, mat=M['base']) for d in (-.9, 0, .9)])
    # sensor
    P['sensor_janela'] = prisma('sensor_janela', esp(ret(0, 58.3, 13.4, 9.4, 1.6)), 4.2, 2.6, .15, [esp(circ(0, 58.3, 2.2, 40)), esp(ret(4.2, 58.3, 2.4, 3.4, .5))], M['vidro'])
    P['sensor_chip'] = prisma('sensor_chip', esp(ret(0, 58.3, 13.3, 9.3, 1.6)), 5.4, 4.3, .1, [esp(circ(0, 58.3, 1.5, 32))], M['preto'])
    P['sensor_lente'] = torno('sensor_lente', [(2.6, .001), (2.7, .9), (3, 1.6), (3.6, 2.15), (5, 2.2), (5, .001)], 'z', (0, 58.3, 0), 40, M['metal'])


if __name__ == '__main__':
    import sys
    from previas import principal
    principal('m900pro', monta, sys.argv[1:])
