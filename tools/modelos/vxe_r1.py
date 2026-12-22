"""VXE Dragonfly R1 – uma carcaça para a linha toda (S, N, SE+, R1, Pro, Pro Max): muda sensor, bateria e placa.

Comprimento e largura: 120,5 × 63,8 mm (topo oficial na escala das medidas anunciadas, ~120,6 × 64 × 37,8 mm).
Topo, lateral direita e três quartos medidos em foto oficial; o fundo é estimado (nenhuma foto oficial dele).
"""
import numpy as np
from nucleo import *
from superlight2 import cantos_abertos, suave_aberta, decalque, junta, anel_z

CORES = {k: dict(casco=v, base='#151617') for k, v in dict(preto='#1c1d1f', branco='#e9eaea', amarelo='#d6c000', rosa='#d81b5c', lilas='#a08fd8', laranja='#ee5a10', sakura='#efc9c6').items()}

T = curva([(-3, 14.6), (0, 16.2), (3.4, 17.8), (9, 20.4), (15.5, 23.3), (20, 25.3), (25, 27.4), (30, 29.4), (35, 31.1), (40.6, 32.7), (46.8, 34.35), (52.4, 35.65), (56, 36.4), (62.3, 37.35),
           (68.5, 37.85), (72, 37.9), (76, 37.75), (80.9, 37.2), (87, 35.8), (93.2, 33.6), (99.4, 30.6), (105.6, 26.3), (110.9, 21.5), (114.3, 17.7), (117.4, 13.3), (119.3, 9.8), (120.4, 7.1)])
Z0 = curva([(0, 13.2), (11.6, 13.2), (20, 12.7), (31, 13.5), (44, 14), (60, 13.4), (80, 11.8), (100, 9), (120, 6.9)])
ZS = curva([(0, 4.4), (3.4, 4.3), (10, 3.6), (18.9, 3.2), (50, 3.2), (81, 3.8), (105.6, 5.1), (116, 6), (120.5, 6.5)])
PE = curva([(10, 3.1), (15, 2.7), (20, 2.42), (31, 2.32), (44, 2.28), (60, 2.3), (80, 2.25), (100, 2.12), (120, 2.05)])
LARG = [(28.75, 13), (29.45, 16), (29.72, 20), (29.92, 25), (29.95, 30), (29.88, 35), (29.8, 40), (29.75, 45), (29.78, 50), (29.88, 55), (30.05, 60), (30.35, 65), (30.75, 70), (31.15, 75), (31.55, 80),
        (31.85, 85), (31.75, 90), (31.05, 95), (29.55, 100), (27.15, 105), (24.35, 109), (21.55, 112), (17.9, 115), (14.6, 117), (11.3, 118.5), (8.2, 119.5), (4.6, 120.2), (0, 120.5)]
RA = polar_xy([(0, .95), (5, 1.3), (10, 2.25), (14.5, 3.5), (20, 5.75), (24, 8), (26.6, 10), (27.85, 11.5)] + LARG)
RB = polar_xy([(0, 3.3), (5, 3.7), (10, 4.7), (14.5, 6.1), (20, 8.7), (24, 11.8), (26.3, 15), (27.3, 20), (27.9, 28), (28.1, 38), (28.1, 48), (28.35, 58), (29.1, 68), (30.1, 78), (30.7, 86), (30.6, 92),
               (29.3, 99), (26.9, 104.8), (24.1, 108.9), (21.3, 111.9), (17.7, 114.9), (14.4, 116.9), (11.1, 118.4), (8, 119.4), (4.5, 120.1), (0, 120.4)])
corpo = Corpo(T, Z0, ZS, PE, RA, RB, 11.6, 120.5, (12, 46), 2.)


def casco(P):
    y, z = P[:, 1], P[:, 2]
    return corpo(P) + .45 / 30 * np.exp(-((y - 52) / 24) ** 2 - ((z - 15) / 6) ** 2) * np.clip((y - 14) / 6, 0, 1)      # pegada levemente côncava


_wv = curva([(-3, 29.7), (12, 29.7), (20, float(corpo.W(20)))])
_zv = curva([(-3, 1), (0, 2), (5, 3.6), (10, 7), (15, 10), (20, float(Z0(20)))])
_pv = curva([(-3, 3.05), (8, 3.05), (13, 2.75), (20, 2.42)])


def teclas(P):
    y = P[:, 1]; f = y < 20
    d = .5 * np.exp(-((np.abs(P[:, 0]) - 15.5) / 6) ** 2) * np.clip((42 - y) / 20, 0, 1) * np.clip((y - 3) / 14, 0, 1)
    return corpo.topo(P + np.c_[0 * y, 0 * y, d], np.where(f, _wv(y), corpo.W(y)), np.where(f, _zv(y), Z0(y)), np.where(f, _pv(y), PE(y)))


C0 = (0, 60, 7.5)
CASCO, TECLAS = Superficie(casco, C0), Superficie(teclas, (0, 45, 6), (1, .7, 1))
MIOLO = Superficie(lambda P: np.logaddexp(40 * (casco(P) + .08), 40 * (teclas(P) + .11)) / 40, C0)      # encontro arredondado
LADO = [(26.02, 48.4), (26.2, 45), (26.36, 40), (26.48, 35), (26.57, 30), (26.63, 25), (26.68, 20), (26.7, 15), (26.68, 11.6)]


def decal(sup, ergue, g, mat):
    return [decalque(sup, ergue, np.array(q.exterior.coords)[:-1], mat, [np.array(h.coords)[:-1] for h in q.interiors]) for q in getattr(g, 'geoms', [g])]


def monta(cor='preto'):
    c = CORES[cor]; P = {}; escuro = cor == 'preto'
    M = dict(casco=material('casco', c['casco'], .4, grao=.08, escala=300), preto=material('interno', '#070708', .6), base=material('base', c['base'], .5, grao=.4, escala=150), lat=material('lateral', '#141517', .42, grao=.1, escala=300),
             borr=material('borracha', '#17181a', .65), aro=material('aro', '#ecedee', .3), led=material('led', '#dfe6ff' if escuro else '#d9d2c0', .3, emite=.35), marca=material('marca', '#dfe1e3' if escuro else '#8f9296', .35),
             ptfe=material('ptfe', '#e4e8ec', .38, sub=.15), metal=material('metal', '#b9bdc2', .25, 1.), lente=material('lente', '#0b0d12', .04, verniz=1), vidro=material('sensor_vidro', '#3a4048', .08, verniz=1))
    # ── teclas ──
    fr = fio([(26.6, 10.5), (26.15, 8.95), (25, 7.35), (23.5, 6.05), (21.9, 5), (19.9, 3.98), (17.5, 2.98), (14.5, 1.98), (10.2, .98), (7.5, .55), (4.98, .3)], .3)
    lado = fio(LADO, .5)
    ct = cantos([(4.98, 1.2), (4.98, 34.9, 1.7), (.36, 34.9, .4), (.36, 51.85, .3), (26.0, 51.85, 3.5)] + [tuple(q) for q in lado] + [tuple(q) for q in fr], .28)
    for nome, s in (('tecla_direita', 1), ('tecla_esquerda', -1)):
        C = TECLAS.de_cima(ct * [s, 1])
        f = np.clip((11.4 - C[:, 1]) / 1.2, 0, 1) * np.clip((np.abs(C[:, 0]) - 5.1) / 1.2, 0, 1)
        fenda = (np.abs(C[:, 0]) < 5.2) & (C[:, 1] > 13) & (C[:, 1] < 35.2)
        P[nome] = painel(nome, TECLAS, C, raio=suave(.3 + .3 * fenda + .5 * f, 3), parede=1.5 + 1.5 * suave(f, 2, 2), desce=.85 * suave(f, 2, 2), malha=.8, mat=M['casco'])
    # ── ponte central com LED ──
    po = cantos([(-3.85, .1, .3), (3.85, .1, .3), (3.85, 13.7, .5), (2, 13.05), (0, 12.85), (-2, 13.05), (-3.85, 13.7, .5)], .25)
    lz = cantos([(-1.95, 9.35, .5), (1.95, 9.35, .5), (1.95, 10.4, .5), (-1.95, 10.4, .5)], .12)
    C = TECLAS.de_cima(po); f = suave((C[:, 1] < .6) * 1., 2)
    P['ponte'] = painel('ponte', TECLAS, C, [(TECLAS.de_cima(lz), .06, .7)], raio=.25 + .15 * f, parede=1.4 + 2.2 * f, desce=.97 * f, off=-.35, malha=.6, mat=M['casco'])
    P['led'] = painel('led', TECLAS, TECLAS.de_cima(np.array(Polygon(lz).buffer(-.04).exterior.coords)[:-1]), raio=.08, parede=.5, off=-.45, malha=.25, mat=M['led'], fechado=False)
    # ── casco ──
    g_ = .55
    dir_ = CASCO.de_cima(cantos_abertos([(26.0 + g_ - .1, 51.85 + .42, 3.8)] + [(x + g_, y) for x, y in lado[:-1]] + [(27.3, 12.9)], .3))
    canto = CASCO.de_lado([(12.2, 15.2), (11.6, 14.6), (10.9, 13.6), (10.2, 12.9), (9.5, 12.55)], 1)
    gg = np.linspace(24.2, 0, 60)
    q = np.array([[RA(a) * np.sin(np.radians(a)), 65 - RA(a) * np.cos(np.radians(a)), 12.7] for a in gg])
    B = suave_aberta(reamostra(np.vstack([dir_, canto, CASCO.ergue(CASCO.plano(q))]), .35, False), 2)
    B = CASCO.ergue(CASCO.plano(B)); BOCA = np.vstack([B, B[::-1][1:] * [-1, 1, 1]])
    fora = CASCO.ergue(CASCO.plano(anel_z(RB, ZS)))
    lat = [cantos([(37.2, 17.7, 2.1), (45, 20.2), (51.8, 21.7, .5), (53, 17.4, .5), (45, 15.9), (38.1, 13.4, 2.2)], .25),
           cantos([(54.1, 22.1, .5), (62, 23.1), (70.6, 23, 2.3), (70.7, 18, 2.3), (62, 18.2), (55.4, 17.8, .5)], .25)]
    usb = cantos([(-4.9, 10.6, 1.2), (4.9, 10.6, 1.2), (6.9, 5.4, .5), (-6.9, 5.4, .5)], .25)
    U = CASCO.raio(np.c_[usb[:, 0], np.full(len(usb), 30.), usb[:, 1]], np.repeat([[0, -1., 0]], len(usb), 0), 0, 40)
    P['casco'] = painel('casco', CASCO, fora, [(BOCA, .35, 1.5)] + [(CASCO.de_lado(k, -1), .2, 1.5) for k in lat] + [(U, .3, 1.4)], raio=.22, parede=1.3, malha=.8, mat=M['casco'])
    for nome, k in zip(('lateral_frente', 'lateral_tras'), lat):
        b = np.array(Polygon(k).buffer(-1.4).buffer(1.05).exterior.coords)[:-1]
        P[nome] = painel(nome, CASCO, CASCO.de_lado(reamostra(b, .25), -1), raio=.55, parede=1.8, off=.75, malha=.6, mat=M['lat'], passos=7)
    # ── miolo, roda, USB ──
    fu = ret(0, 7.9, 11.5, 5.4, .8); fu = np.c_[fu[:, 0], np.full(len(fu), 30.), fu[:, 1]]
    P['miolo'] = painel('miolo', MIOLO, MIOLO.ergue(MIOLO.plano(anel_z(lambda g: RB(g) - 2, lambda y: ZS(y) + .3))), [(MIOLO.de_cima(ret(0, 24.4, 9.4, 21, 2)), .1, 9), (MIOLO.raio(fu, np.repeat([[0, -1., 0]], len(fu), 0), 0, 40), .1, 1)],
                        raio=.1, parede=1, malha=1.6, mat=M['preto'], fechado=False)
    cen = (0, 24.9, 21.2)
    dente = lambda a, i: (.2 * (np.cos(a * 84) > -.1) if 1 <= i <= 6 else 0)
    P['roda_borracha'] = torno('roda_borracha', [(-3, 10.3), (-3, 10.7), (-2.6, 10.9), (-1.2, 11.02), (1.2, 11.02), (2.6, 10.9), (3, 10.7), (3, 10.3)], centro=cen, seg=504, mat=M['borr'], ond=dente)
    P['roda_aro'] = torno('roda_aro', [(-3.75, 9), (-3.75, 10.3), (-3.5, 10.65), (-3.02, 10.75), (-3.02, 10.3), (3.02, 10.3), (3.02, 10.75), (3.5, 10.65), (3.75, 10.3), (3.75, 9), (3.4, 8.6), (-3.4, 8.6)], centro=cen, seg=160, mat=M['aro'])
    P['roda_eixo'] = torno('roda_eixo', [(-8.5, 1.3), (-8.5, 2), (-3.4, 2.2), (-2.4, 3), (2.4, 3), (3.4, 2.2), (8.5, 2), (8.5, 1.3)], centro=cen, seg=48, mat=M['aro'])
    for i in range(5):
        a = 2 * np.pi * i / 5 + .9; s = np.array([(-.9, 2.4), (.9, 2.4), (.6, 6), (1, 8.9), (-1, 8.9), (-.6, 6)])
        P[f'roda_raio{i}'] = prisma(f'roda_raio{i}', reamostra(np.c_[s[:, 1] * np.cos(a) - s[:, 0] * np.sin(a) + cen[1], s[:, 1] * np.sin(a) + s[:, 0] * np.cos(a) + cen[2]], .4), -.9, .9, .25, mat=M['aro'], plano='yz')
    P['usb_bloco'] = prisma('usb_bloco', ret(0, 8, 14, 6, .4), 14, 4.6, .2, [ret(0, 8, 9.3, 3.5, 1.7)[::-1]], M['preto'], 'xz')
    P['usb_metal'] = prisma('usb_metal', ret(0, 8, 9, 3.2, 1.58), 14, 4.75, .1, [ret(0, 8, 8.3, 2.5, 1.24)[::-1]], M['metal'], 'xz')
    P['usb_lingua'] = prisma('usb_lingua', ret(0, 8, 6.7, .7, .1), 14, 5.6, .1, mat=M['preto'], plano='xz')
    P['usb_escuro'] = prisma('usb_escuro', ret(0, 8, 13, 6, .4), 15, 13.4, .1, mat=M['preto'], plano='xz')
    # ── nome na lateral direita (só existe no Pro Max; nas outras versões, esconder) ──
    from teclado import letra, affinity
    x, g = 0, []
    for t, w in (('VXE', 7.0), ('R1', 3.1), ('PRO', 6.6), ('M', 2.2), ('V', 2.1), ('X', 2.2)):
        k = letra(t, 'varela-round-400.ttf', 2.25, 1., .02); b = k.bounds; k = affinity.scale(k, w / (b[2] - b[0]), -1 if t == 'V' else 1, origin=(b[0], 0)); g.append(affinity.translate(k, x - b[0], 0))
        x += w + {'VXE': 1.7, 'R1': 1.1, 'PRO': 1.8}.get(t, .35)
    P['marca_lateral'] = junta('marca_lateral', [o for k in g for o in decal(CASCO, lambda q: CASCO.de_lado(np.c_[48 - q[:, 0], 10.2 + q[:, 1] - .02 * q[:, 0]], 1), k, M['marca'])])
    fundo(P, M)
    return P


def fundo(P, M):
    n = 720; g = np.linspace(0, 360, n, endpoint=False); s, c = np.sin(np.radians(g)), np.cos(np.radians(g)); a = np.abs((g + 180) % 360 - 180)
    rb = RB(g) - .25; zs = ZS(65 - rb * c); ins = np.interp(a, [0, 25, 45, 90, 130, 155, 180], [2.6, 2.4, 2.2, 2.2, 4, 7, 9])
    V, F = [], []
    for k in np.r_[-.25, np.linspace(0, 1, 12)]:
        r = rb - (ins * max(k, 0) ** 1.35 if k >= 0 else .8); V.append(np.c_[r * s, 65 - r * c, zs + (.75 - zs) * k if k >= 0 else zs + .9])
    for i in range(len(V) - 1):
        F += [(i * n + j, (i + 1) * n + j, (i + 1) * n + (j + 1) % n, i * n + (j + 1) % n) for j in range(n)]
    P['base_saia'] = objeto('base_saia', np.vstack(V), F, None, M['base'])
    pl = np.c_[(rb - ins) * s, 65 - (rb - ins) * c]; fol = lambda k, d: np.array(Polygon(k).buffer(d).exterior.coords)[:-1]
    p1 = np.array(Polygon(pl).buffer(-2.6).intersection(Polygon([(-40, 0), (40, 0), (40, 24), (-40, 24)])).buffer(-1.5).buffer(1.5).exterior.coords)[:-1]
    p2 = np.array(Polygon(pl).buffer(-2.6).intersection(Polygon([(-40, 92), (40, 92), (40, 130), (-40, 130)])).buffer(-1.5).buffer(1.5).exterior.coords)[:-1]
    sen, chv = ret(0, 60, 10, 14, 3.4), ret(15, 60, 6.6, 11, 3.2)
    P['base'] = prisma('base', reamostra(pl, .5), 2.2, .7, .05, [reamostra(fol(p1, .7), .4), reamostra(fol(p2, .7), .4), sen, chv], M['base'])
    P['base_piso'] = prisma('base_piso', reamostra(fol(pl, -1), .6), 2.7, 1.15, .1, [chv, ret(0, 60, 7, 11, 2)], M['base'])
    for i, k in enumerate((p1, p2)):
        P[f'pe_{i}'] = prisma(f'pe_{i}', reamostra(k, .4), 1.15, .02, .22, mat=M['ptfe'])
    P['sensor_moldura'] = prisma('sensor_moldura', ret(0, 60, 9.7, 13.7, 3.3), 2.2, .95, .35, [ret(0, 60, 7.4, 11, 1.7)], M['base'])
    P['sensor_janela'] = prisma('sensor_janela', ret(0, 60, 7.6, 11.2, 1.7), 3.2, 2, .15, [circ(0, 58.4, 2.2, 40), ret(0, 63, 3.4, 2.4, .5)], M['vidro'])
    P['sensor_chip'] = prisma('sensor_chip', ret(0, 60, 7.6, 11.2, 1.7), 4.6, 3.6, .1, mat=M['preto'])
    P['sensor_lente'] = torno('sensor_lente', [(1.95, .001), (2.05, .9), (2.4, 1.6), (3, 2.15), (4.5, 2.2), (4.5, .001)], 'z', (0, 58.4, 0), 40, M['metal'])
    P['chave_fundo'] = prisma('chave_fundo', ret(15, 60, 6.8, 11.2, 3.3), 4, 2.6, .1, mat=M['preto'])
    P['chave'] = prisma('chave', ret(15, 58, 3.6, 5.6, 1.7), 2.8, 1.4, .3, mat=M['base'])


if __name__ == '__main__':
    import sys
    from previas import principal
    principal('vxe_r1', monta, sys.argv[1:])
