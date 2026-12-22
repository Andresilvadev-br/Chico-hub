"""Delux M800 Pro (PAW3395) – 124 × 64 × 38 mm (medidas oficiais; 55 mm na pegada).

Contornos medidos no material oficial: topo, lateral com cotas, fundo e três quartos.
Peças: duas teclas, friso brilhante em V, traseira, laterais texturizadas, botões
laterais, botão de DPI, roda, queixo com USB-C, base, pés de PTFE, sensor, chave e receptor.
"""
import numpy as np
from nucleo import *
from superlight2 import cantos_abertos, suave_aberta, decalque, letras, junta, anel_z

CORES = {
    'preto': dict(casco='#1d1e20', friso='#0c0d0f', lado='#1a1b1d', botao='#141517', borr='#1b1c1e', aro='#c9ccd0', marca='#d5d8db', base='#1a1b1d'),
    'branco': dict(casco='#ebebea', friso='#e4e4e4', lado='#e6e6e5', botao='#ededec', borr='#dedfdf', aro='#a4a7ab', marca='#8b8f94', base='#e2e2e1'),
    'rosa': dict(casco='#ea7fa4', friso='#e26e97', lado='#e5779d', botao='#ea7fa4', borr='#e9e6e8', aro='#b3b6ba', marca='#f7e9ef', base='#e27a9e'),
}

T = curva([(-3, 12.2), (0, 14.1), (2, 15.6), (5, 17.2), (8, 18.8), (12, 20.8), (14, 21.8), (20, 24.7), (25, 27), (30, 29.2), (35, 31.2), (40, 32.7), (45, 34), (50, 35.25),
           (55, 36.5), (60, 37.4), (65, 37.85), (69, 38), (75, 37.6), (80, 36.9), (85, 35.8), (90, 34.2), (95, 32.2), (100, 29.75), (105, 26.6), (110, 22.75), (115, 18),
           (118, 14.6), (121, 10.9), (123, 8.2), (124, 6.4)])
CINT = curva([(5.4, 10.9), (9, 12.3), (15, 14.6), (22, 17.4), (31, 20.4), (40.8, 23), (47, 24.5), (52.8, 25.4), (61.8, 25.8), (68, 25.6), (72.3, 25), (76, 24), (79.9, 22.4), (84, 20),
              (87.4, 17.5), (91, 14.3), (94.1, 11), (97, 7.2), (99.4, 2.9)])        # linha da cintura: divide topo e lateral
Z0 = curva([(0, 11.9), (11.6, 11.9), (18, 13.1), (25, 15), (40, 18.2), (55, 20), (68, 19.6), (80, 17), (95, 12.5), (110, 8.6), (124, 5.9)])
ZS = curva([(0, 1.6), (18, 1.9), (30, 2.3), (100, 2.4), (110, 2.8), (118, 4), (124, 5.6)])
PE = curva([(8, 2.7), (20, 2.75), (45, 2.65), (65, 2.45), (80, 2.35), (100, 2.2), (124, 2.05)])

LARG = [(29.75, 13), (30.15, 15), (30.6, 18), (31, 22), (31.25, 26), (31.4, 30), (31.35, 35), (31.1, 40), (30.7, 45), (30.25, 50), (29.85, 55), (29.65, 60), (29.55, 65), (29.55, 70),
        (29.8, 75), (30.25, 80), (30.8, 85), (31.3, 90), (31.2, 95), (30.3, 100), (28.75, 105), (26.9, 109), (24.2, 113), (21.5, 116), (18.5, 118.5), (14.9, 120.5), (11.2, 122),
        (7.95, 123), (4.4, 123.7), (0, 124)]
RA = polar_xy([(0, 3.4), (6, 3.9), (12, 5.6), (18, 7.4), (23, 8.8), (26.3, 9.9), (28.6, 11.4)] + LARG)
RB = polar_xy([(0, 13), (8, 13.35), (15, 14.4), (22, 16.5), (27.4, 18.7), (27.55, 21), (27.5, 30), (27.2, 45), (27.05, 60), (27.6, 70), (29.3, 82), (30.5, 90), (30.5, 95), (29.7, 100),
               (28.2, 105), (26.4, 109), (23.8, 113), (21.1, 116), (18.1, 118.5), (14.6, 120.5), (10.9, 122), (7.7, 122.95), (4.2, 123.6), (0, 123.85)], vivo=True)

corpo = Corpo(T, Z0, ZS, PE, RA, RB, 11.9, 124, (22, 32), 1.35)
_wv = curva([(-3, 30.4), (12, 30.4), (20, float(corpo.W(20)))])
_zv = curva([(-3, 5), (0, 6.5), (6, 8.8), (12, 11.2), (20, float(Z0(20)))])
_pv = curva([(-3, 1.7), (0, 1.72), (8, 1.84), (12, 2.1), (20, float(PE(20)))])


FRENTE = [(29.75, 12.3), (29.15, 10.9), (28.3, 9.7), (27.4, 8.75), (26.3, 8), (24.6, 7.45), (22, 6.85), (18.4, 5.85), (15.6, 4.8), (13.2, 3.8), (10.6, 2.75), (8.3, 1.75), (6.4, .95), (5, .4), (3.4, -.05), (.55, -.32)]
_yf = curva([(0, -.32)] + FRENTE[::-1])
_lab = curva([(0, 14.1), (5, 14.1), (10, 14), (15.6, 13.8), (22, 13.5), (26.3, 13.25), (28.3, 13.2), (29.7, 13.35)])   # altura da borda da frente (foto lateral)


def _queda():
    x = np.linspace(0, 29.6, 240)
    y = _yf(x)
    z0, p = _zv(y), _pv(y)
    z = z0 + (T(y) - z0) * np.maximum(1 - (x / _wv(y)) ** p, 0) ** (1 / p)
    d = np.maximum(z - _lab(x), 0)
    for _ in range(60):
        d[1:-1] = (d[:-2] + 2 * d[1:-1] + d[2:]) / 4
    return lambda v: np.interp(v, x, d)


_cai = _queda()


def teclas(P):
    x, y = np.abs(P[:, 0]), P[:, 1]
    fr = y < 20
    rolo = np.clip(1 - (y - _yf(x)) / 11, 0, 1.1)
    d = _cai(x) * rolo * rolo * (3 - 2 * np.minimum(rolo, 1))
    d = d + .45 * np.exp(-((x - 14.5) / 6.5) ** 2) * np.clip((44 - y) / 20, 0, 1) * np.clip((y - 6) / 12, 0, 1)   # cova dos dedos
    Q = P + np.c_[np.zeros(len(P)), np.zeros(len(P)), d]
    return corpo.topo(Q, np.where(fr, _wv(y), corpo.W(y)), np.where(fr, _zv(y), Z0(y)), np.where(fr, _pv(y), PE(y)))


# friso em V: começa rebaixado junto às teclas e sobe até a traseira
V1 = np.array([(5.7, 48.15), (11.05, 57.35), (28.4, 66.25)])
V2 = np.array([(5.05, 52.7), (9.4, 61.1), (28.4, 70.95)])


def _dist(P, v):
    q = np.c_[np.abs(P[:, 0]), P[:, 1]]
    L = np.vstack([[0, v[0, 1]], v])
    d = np.full(len(q), 1e9)
    for a, b in zip(L[:-1], L[1:]):
        t = np.clip(((q - a) @ (b - a)) / ((b - a) @ (b - a)), 0, 1)
        d = np.minimum(d, np.linalg.norm(q - a - t[:, None] * (b - a), axis=1))
    return d


def friso(P):
    a, b = _dist(P, V1), _dist(P, V2)
    return corpo(P) + 1.35 / 26 * np.clip(b / np.maximum(a + b, 1e-6), 0, 1)


C0 = (0, 62, 7.5)
CORPO, TECLAS, FRISO = Superficie(corpo, C0), Superficie(teclas, (0, 45, 6), (1, .7, 1)), Superficie(friso, C0)
MIOLO = Superficie(lambda P: np.maximum(corpo(P) + .085, teclas(P) + .11), C0)


def cint(y0, y1, dz=0., passo=.5, lado=1, sup=CORPO):
    y = np.linspace(y0, y1, max(3, int(abs(y1 - y0) / passo)))
    return sup.de_lado(np.c_[y, CINT(y) + dz], lado)


def liga(*partes, passo=.35, volta=1):
    """Junta trechos 3D num contorno fechado e assenta na superfície."""
    P = reamostra(np.vstack(partes), passo)
    return suave(P, 1, volta) if volta else P


def monta(cor='preto'):
    c = CORES[cor]
    P = {}
    claro = cor != 'preto'
    M = dict(casco=material('uv_fosco', c['casco'], .46, grao=.06, escala=300), friso=material('friso', c['friso'], .13, verniz=.7), lado=trama(material('lateral', c['lado'], .5), 1.15, .42),
             botao=material('botao_lateral', c['botao'], .34), preto=material('interno', '#060607', .6), base=material('base', c['base'], .55, grao=.6, escala=140),
             queixo=material('queixo', c['base'], .34), borr=material('borracha', c['borr'], .6), aro=material('aro', c['aro'], .22, .85), marca=material('marca', c['marca'], .25, .55),
             ptfe=material('ptfe', '#e4e8ec', .38, sub=.15), grav=material('gravado', '#08090a' if not claro else '#9a9da1', .4), lente=material('lente', '#0b0d12', .04, verniz=1),
             vidro=material('sensor_vidro', '#3a4048', .08, verniz=1), metal=material('metal', '#b9bdc2', .25, 1.), usb=material('usb_bloco', '#101113' if not claro else c['base'], .4))
    g_ = .22                                                    # metade da folga entre peças

    # ── teclas ──
    frente = fio(FRENTE, .3)
    V = cantos([(0, 40), (.42, 40), (.42, 47.95, .3), (5.55, 47.95, 1.7), (10.8, 57.2, 1.6), (28.45, 66.05), (28.4, 40)], .3)
    i0 = np.argmin(np.hypot(V[:, 0] - .42, V[:, 1] - 41)); i1 = np.argmin(np.hypot(V[:, 0] - 28.4, V[:, 1] - 66))
    V = V[i0:i1]
    fenda = cantos([(.52, 4), (.52, 11.05, .4), (4.55, 11.05, 1.5), (4.55, 30.2, 1.5), (.42, 30.2, .3), (.42, 34.85, .4), (2.55, 34.85, .9), (3.1, 38), (3.18, 40.4), (3.1, 42.8), (2.55, 45.75, .9), (.42, 45.75, .3), (.42, 46.6), (12, 46.6), (12, 4)], .28)
    j0 = np.argmin(np.hypot(fenda[:, 0] - .52, fenda[:, 1] - 5)); j1 = np.argmin(np.hypot(fenda[:, 0] - .42, fenda[:, 1] - 46.4))
    fenda = fenda[j0:j1 + 1] if j1 > j0 else np.vstack([fenda[j0:], fenda[:j1 + 1]])
    for nome, s in (('tecla_direita', 1), ('tecla_esquerda', -1)):
        m = np.array([s, 1])
        lado = cint(65.6, 12.9, g_ + .12, lado=s, sup=TECLAS)
        C = liga(TECLAS.de_cima(fenda * m), TECLAS.de_cima(V[2:-1] * m), lado, TECLAS.de_cima(frente * m), passo=.3)
        C = TECLAS.ergue(TECLAS.plano(C))
        fr = np.clip((12.4 - C[:, 1]) / 1.2, 0, 1) * np.clip((np.abs(C[:, 0]) - .7) / 1.5, 0, 1)
        roda = (np.abs(C[:, 0]) < 5) & (C[:, 1] > 10.8) & (C[:, 1] < 30.4)
        v = (C[:, 1] > 47) & (np.abs(C[:, 0]) > .6) & (C[:, 2] > CINT(C[:, 1]) + 1)
        r = suave(.28 + .4 * roda + .2 * v + .62 * fr, 2)
        P[nome] = painel(nome, TECLAS, C, raio=r, parede=1.5 + .9 * suave(fr, 2, 2), desce=.8 * suave(fr, 2, 2), malha=.8, mat=M['casco'])

    # ── botão de DPI ──
    d = cantos([(-2.05, 35.45, .7), (2.05, 35.45, .7), (2.62, 40.3), (2.05, 45.15, .7), (-2.05, 45.15, .7), (-2.62, 40.3)], .2)
    P['botao_dpi'] = painel('botao_dpi', TECLAS, TECLAS.de_cima(d), raio=.6, parede=2.2, off=.75, malha=.5, mat=M['botao'], passos=4)

    # ── friso ──
    f1 = cantos([(0, 48.35), (5.75, 48.35, 1.5), (11.1, 57.5, 1.6), (28.6, 66.45), (28.6, 80), (0, 80)], .3)
    f2 = cantos([(0, 52.6), (4.95, 52.6, 1.1), (9.35, 61.0, 1.8), (28.6, 70.9), (28.6, 85), (0, 85)], .3)
    corta = lambda f, y: f[(f[:, 1] <= y) & (f[:, 0] > .001)][np.argsort(np.arctan2(f[(f[:, 1] <= y) & (f[:, 0] > .001)][:, 0], 90 - f[(f[:, 1] <= y) & (f[:, 0] > .001)][:, 1]))]
    a1, a2 = corta(f1, 66.1), corta(f2, 70.5)
    h1 = np.vstack([a1[::-1] * [-1, 1], a1]); h2 = np.vstack([a2[::-1] * [-1, 1], a2])
    C = liga(FRISO.de_cima(h1), cint(66.4, 70.7, g_, lado=1, sup=FRISO), FRISO.de_cima(h2[::-1]), cint(70.7, 66.4, g_, lado=-1, sup=FRISO), passo=.3)
    P['friso'] = painel('friso', FRISO, FRISO.ergue(FRISO.plano(C)), raio=.12, parede=1.4, malha=.6, mat=M['friso'], passos=3)

    # ── traseira ──
    b2 = cantos([(0, 52.78), (4.85, 52.78, 1.1), (9.25, 61.15, 1.8), (28.6, 71.1), (28.6, 85), (0, 85)], .3)
    a3 = corta(b2, 70.7); h3 = np.vstack([a3[::-1] * [-1, 1], a3])
    an = anel_z(RB, lambda y: ZS(y) + .02, 1440)
    an = an[an[:, 1] > 99.5]; an = an[np.argsort(np.arctan2(an[:, 0], an[:, 1] - 65))]             # da esquerda para a direita, por trás
    C = liga(CORPO.de_cima(h3), cint(71.1, 99.2, g_, lado=1), an[::-1], cint(99.2, 71.1, g_, lado=-1), passo=.35)
    P['traseira'] = painel('traseira', CORPO, CORPO.ergue(CORPO.plano(C)), raio=.2, parede=1.4, malha=.9, mat=M['casco'])

    # ── laterais texturizadas ──
    for nome, s in (('lateral_direita', 1), ('lateral_esquerda', -1)):
        L = lambda q: CORPO.de_lado(np.array(q, float), s)
        baixo = np.linspace(98.9, 18.3, 170); baixo = np.c_[baixo, np.full(170, 2.62)]
        fr = np.linspace([17.5, 2.75], [9.9, 11.7], 26)
        if s > 0:
            topo = [cint(10.2, 98.9, -g_ - .1, lado=1)]
        else:                                                     # recorte dos botões laterais
            topo = [cint(10.2, 39.7, -g_ - .1, lado=-1), L(fio([(40.1, 22.3), (43.7, 17.5)], .3)), L(fio([(44, 17.35), (51, 19), (59, 20.1), (68, 20.35), (75.6, 19.35)], .3)),
                    L(fio([(76, 19.5), (79.6, 22.1)], .3)), cint(80.1, 98.9, -g_ - .1, lado=-1)]
        C = liga(*topo, L(baixo), L(fr), passo=.35)
        P[nome] = painel(nome, CORPO, CORPO.ergue(CORPO.plano(C)), raio=.22, parede=1.4, malha=.8, mat=M['lado'], passos=4)

    # ── botões laterais ──
    for nome, k in (('botao_frente', [(41, 22.65), (47, 24.05), (53, 24.95), (58.7, 25.3), (58.7, 20.55), (51, 19.45), (44.5, 17.95)]),
                    ('botao_tras', [(60, 25.35), (66, 25.3), (72, 24.65), (78.8, 22.45), (75.5, 19.9), (68, 20.85), (60, 20.65)])):
        q = cantos([(y, z, .35) if i in (0, 3, 4, 6) else (y, z) for i, (y, z) in enumerate(k)], .25)
        P[nome] = painel(nome, CORPO, CORPO.de_lado(q, -1), raio=.62, parede=2, off=.95, malha=.55, mat=M['botao'], passos=4)

    # ── queixo com vão do USB ──
    t = anel_z(RA, 11, 2880); an = np.degrees(np.arctan2(t[:, 0], 65 - t[:, 1])); lim = 27.4
    k = np.linspace(-lim, lim, 170)
    cima_ = np.c_[RA(k) * np.sin(np.radians(k)), 65 - RA(k) * np.cos(np.radians(k)), 11.35 - .75 * np.abs(k) / lim]
    k2 = np.linspace(lim + 1.4, -lim - 1.4, 170)
    q = np.linspace(0, 1, 26)[1:-1]
    f_dir = CORPO.de_lado(np.c_[9.78 + (17.38 - 9.78) * q, 11.4 + (2.75 - 11.4) * q], 1)
    f_esq = f_dir[::-1] * [-1, 1, 1]
    bx = np.c_[RB(k2) * np.sin(np.radians(k2)), 65 - RB(k2) * np.cos(np.radians(k2)), np.full(170, 1.95)]
    bx = bx[np.abs(bx[:, 0]) < 27.2]
    C = liga(cima_, f_dir, bx, f_esq, passo=.3, volta=2)
    u = cantos([(-5.9, 10.2, .4), (5.9, 10.2, .4), (5.9, 2.6, .4), (-5.9, 2.6, .4)], .25)
    U = CORPO.raio(np.c_[u[:, 0], np.full(len(u), 30.), u[:, 1]], np.repeat([[0, -1., 0]], len(u), 0), 0, 40)
    P['queixo'] = painel('queixo', CORPO, CORPO.ergue(CORPO.plano(C)), [(U, .2, 5)], raio=.22, parede=1.4, malha=.7, mat=M['queixo'])
    P['usb_bloco'] = prisma('usb_bloco', ret(0, 6.45, 10.8, 6.7, 1.2), 15, 5.6, .5, [ret(0, 6.7, 9.3, 3.5, 1.7)[::-1]], M['usb'], 'xz')
    P['usb_metal'] = prisma('usb_metal', ret(0, 6.7, 9, 3.2, 1.58), 15, 6.1, .1, [ret(0, 6.7, 8.3, 2.5, 1.24)[::-1]], M['metal'], 'xz')
    P['usb_lingua'] = prisma('usb_lingua', ret(0, 6.7, 6.7, .7, .1), 15, 6.8, .1, mat=M['preto'], plano='xz')
    P['usb_escuro'] = prisma('usb_escuro', ret(0, 6.4, 12, 7.6, .4), 17, 13, .1, mat=M['preto'], plano='xz')

    # ── miolo ──
    mf = MIOLO.ergue(MIOLO.plano(anel_z(lambda g: RB(g) - 2.2, lambda y: ZS(y) + .3)))
    fu = ret(0, 6.4, 11.5, 6.4, 1); fu = np.c_[fu[:, 0], np.full(len(fu), 30.), fu[:, 1]]
    P['miolo'] = painel('miolo', MIOLO, mf, [(MIOLO.de_cima(ret(0, 21, 9, 21, 2)), .1, 8), (MIOLO.raio(fu, np.repeat([[0, -1., 0]], len(fu), 0), 0, 40), .1, 1)], raio=.1, parede=1, malha=1.6, mat=M['preto'], fechado=False)

    # ── roda ──
    cen = (0, 23, 19.2)
    rib = lambda a, i: (-.42 * (np.cos(a * 40) < -.35) if 2 <= i <= 7 else 0)
    P['roda_borracha'] = torno('roda_borracha', [(-2.75, 8.6), (-2.75, 9.25), (-2.5, 9.5), (-2.1, 9.72), (-1, 9.75), (1, 9.75), (2.1, 9.72), (2.5, 9.5), (2.75, 9.25), (2.75, 8.6)], centro=cen, seg=480, mat=M['borr'], ond=rib)
    P['roda_aro'] = torno('roda_aro', [(-3.95, 7.9), (-3.95, 9), (-3.7, 9.4), (-2.8, 9.55), (-2.76, 9.3), (-2.76, 8.7), (2.76, 8.7), (2.76, 9.3), (2.8, 9.55), (3.7, 9.4), (3.95, 9), (3.95, 7.9), (3.4, 7.5), (-3.4, 7.5)],
                               centro=cen, seg=160, mat=M['aro'])
    P['roda_disco'] = torno('roda_disco', [(-8.5, 1.2), (-8.5, 2), (-3, 2.2), (-2.6, 7.6), (2.6, 7.6), (3, 2.2), (8.5, 2), (8.5, 1.2)], centro=cen, seg=96, mat=M['preto'])

    # ── símbolo ──
    X = [[(-7.6, 100.95), (-7.1, 100.8), (-1.1, 104.25), (-1.15, 104.6), (-4.2, 104.7), (-7.55, 101.4)],
         [(7.95, 100.8), (8.4, 101.15), (3.45, 106.25), (2.7, 106.75), (.2, 106.85), (-7.1, 110.05), (-7.55, 109.65), (-2.6, 105.6), (-1.7, 105.15), (.5, 105.1)],
         [(1.75, 107.3), (4.7, 107.1), (5.2, 107.25), (8.3, 109.65), (7.95, 110), (1.9, 107.65)]]
    P['marca'] = junta('marca', [decalque(CORPO, lambda q: CORPO.de_cima(q, 6), k, M['marca']) for k in X])
    base(P, M)
    return P


def base(P, M):
    esp = lambda q: np.asarray(q, float) * [-1, 1]                                     # visto de baixo → x real
    n = 1080
    g = np.linspace(0, 360, n, endpoint=False)
    s, c = np.sin(np.radians(g)), np.cos(np.radians(g))
    RC = polar_xy([(0, 15.75), (10, 16.5), (18, 18.4), (25.3, 21.4), (25.75, 24), (25.7, 32), (25, 50), (24.8, 60), (25.7, 74), (27.6, 84), (28.8, 92), (28.3, 99), (26.3, 106), (22.4, 112.4),
                   (17.4, 117), (11, 120.1), (5, 121.4), (0, 121.7)], vivo=True)
    rb, rc = RB(g) - .12, RC(g)
    zs = ZS(65 - rb * c)
    V, F = [], []
    for r, z in ((rb - 1.3, zs + .9), (rb, zs), (rb * .97 + rc * .03, zs - .06), (rc * .9 + rb * .1, .95 * np.ones(n)), (rc, .8 * np.ones(n)), (rc - .5, .72 * np.ones(n))):
        V.append(np.c_[r * s, 65 - r * c, z])
    for i in range(len(V) - 1):
        for j in range(n):
            q = (j + 1) % n
            F.append((i * n + j, (i + 1) * n + j, (i + 1) * n + q, i * n + q))
    P['base_saia'] = objeto('base_saia', np.vstack(V), F, None, M['base']); arestas(P['base_saia'], 14)
    fol = lambda k, d: np.array(Polygon(k).buffer(d).exterior.coords)[:-1]
    m1 = fio([(0, 17.85), (6, 18.1), (12, 19), (18, 20.9), (22.4, 23.1)]); m2 = fio([(22.6, 29.75), (17, 27.3), (11, 25.3), (5, 24.2), (0, 23.9)])
    A = np.vstack([m1, m2]); p1 = cantos([tuple(q) for q in m1[1:]] + [(24.05, 24.4, 1.1), (24.1, 30.1, 1.4)] + [tuple(q) for q in m2] + [tuple(q * [-1, 1]) for q in m2[::-1][1:]]
                                        + [(-24.1, 30.1, 1.4), (-24.05, 24.4, 1.1)] + [tuple(q * [-1, 1]) for q in m1[::-1]], .35)
    arco = fio([(23.6, 94.8), (23, 99), (21.2, 104), (18.1, 108.8), (13.8, 112.6), (8, 115.2), (0, 116.2), (-8, 115.2), (-13.8, 112.6), (-18.1, 108.8), (-21.2, 104), (-23, 99), (-23.6, 94.8)])
    p2 = cantos([(-23.55, 92.7, 1.9), (23.55, 92.7, 1.9)] + [tuple(q) for q in arco[1:-1]], .35)
    recep, chave, disco = ret(-18.9, 73.2, 6.9, 22.6, 3.4), ret(13.75, 76.7, 6.7, 12, 3.3), circ(13.65, 43.4, 3.02, 72)
    sens = ret(0, 58.75, 10.4, 15.2, 3.4)
    planta = np.c_[rc * s, 65 - rc * c]; pl = np.array(Polygon(planta).buffer(-.45).exterior.coords)[:-1]
    P['base'] = prisma('base', reamostra(pl, .5), 2.2, .7, .05, [esp(fol(p1, .75)), esp(fol(p2, .75)), esp(recep), esp(chave), esp(disco), esp(sens)], M['base'])
    P['base_piso'] = prisma('base_piso', reamostra(np.array(Polygon(planta).buffer(-1).exterior.coords)[:-1], .6), 2.7, 1.15, .1, [esp(recep), esp(chave), esp(fol(sens, -1.4))], M['base'])
    for i, k in enumerate((p1, p2)):
        P[f'pe_{i}'] = prisma(f'pe_{i}', esp(k), 1.15, .02, .22, mat=M['ptfe'])
    P['botao_modo'] = prisma('botao_modo', esp(circ(13.65, 43.4, 2.85, 72)), 1.15, .8, .15, mat=M['base'])
    # sensor
    P['sensor_moldura'] = prisma('sensor_moldura', esp(ret(0, 58.75, 10.1, 14.9, 3.3)), 2.2, .95, .35, [esp(ret(0, 58.75, 7.5, 11.2, 1.7))], M['base'])
    P['sensor_janela'] = prisma('sensor_janela', esp(ret(0, 58.75, 7.7, 11.4, 1.7)), 3.2, 2.0, .15, [esp(circ(0, 57, 2.2, 40)), esp(ret(0, 61.7, 3.4, 2.4, .5))], M['vidro'])
    P['sensor_chip'] = prisma('sensor_chip', esp(ret(0, 58.75, 7.6, 11.3, 1.7)), 4.5, 3.4, .1, [esp(circ(0, 57, 1.5, 32)), esp(ret(0, 61.6, 3, 2.4, .4))], M['preto'])
    P['sensor_lente'] = torno('sensor_lente', [(1.95, .001), (2.05, .9), (2.4, 1.6), (3, 2.15), (4.5, 2.2), (4.5, .001)], 'z', (0, 57, 0), 40, M['metal'])
    # receptor guardado
    P['receptor_vao'] = prisma('receptor_vao', esp(ret(-18.9, 73.2, 7.1, 22.8, 3.5)), 8, 5.5, .1, mat=M['preto'])
    P['receptor'] = prisma('receptor', esp(ret(-18.7, 75, 6.3, 15.2, .7)), 5.5, 1.35, .35, mat=M['queixo'])
    zc = lambda k, h, z, m: prisma('g', esp(k), z + .1, z, 0, [esp(x) for x in h], m, passos=2)
    gira = lambda a, x, y: np.c_[x - a[:, 1], y - a[:, 0]]                # texto deitado
    FB = '/usr/share/fonts/opentype/inter/Inter-Medium.otf'
    tx = [zc(gira(a, -17.6, 81.3), [gira(h, -17.6, 81.3) for h in hs], 1.33, M['grav']) for a, hs in letras('DELUX', 2.2, 12.2)]
    P['receptor_marca'] = junta('receptor_marca', tx)
    # chave
    P['chave_fundo'] = prisma('chave_fundo', esp(ret(13.75, 76.7, 6.9, 12.2, 3.4)), 4, 2.6, .1, mat=M['preto'])
    P['chave'] = junta('chave', [prisma('c', esp(ret(13.75, 78, 3.3, 7, 1.6)), 2.6, 1.7, .3, mat=M['queixo'])] + [prisma('c', esp(ret(13.75, 78 + d, 3, .7, .1)), 1.8, 1.25, .2, mat=M['queixo']) for d in (-1.3, 0, 1.3)])
    tx = [zc(np.c_[18.4 + a[:, 1], 70.7 + a[:, 0]] * [1, 1], [np.c_[18.4 + h[:, 1], 70.7 + h[:, 0]] for h in hs], .69, M['grav']) for a, hs in letras('ON OFF', 1.7, 11.4)]
    P['chave_texto'] = junta('chave_texto', tx)


if __name__ == '__main__':
    import sys
    from previas import principal
    principal('m800pro', monta, sys.argv[1:])
