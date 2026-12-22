"""Akko / MonsGeek FUN60 Pro e Max – mesma carcaça de ABS.

Largura e profundidade tiradas da foto de topo pela distância entre teclas (19,05 mm): 293,5 × 102,6 mm.
Alturas da frente e de trás medidas nas fotos de canto; o fundo é estimado (sem foto oficial desse lado).
"""
from teclado import *

W, D = 293.5, 102.6
R_ = ANSI60 + [[('ctrl_e', 1.25), ('win', 1.25), ('alt_e', 1.25), ('espaco', 6.25), ('alt_d', 1.25), ('fn', 1.25), ('menu', 1.25), ('ctrl_d', 1.25)]]
PERFIL = [((10.4, 8.7), (2.85, .9, 3.2)), ((8.7, 7.7), (2.85, .9, 3.3)), ((7.4, 7.5), (2.85, .9, 3.3)), ((6.9, 8.1), (2.85, .9, 3.4)), ((6.9, 8.1), (2.85, .9, 3.4))]
NOME = dict(esc='Esc', tab='Tab', caps='Caps', ctrl_e='Ctrl', ctrl_d='Ctrl', win='Win', alt_e='Alt', alt_d='Alt', fn='Fn', menu='Menu', shift_e='Shift', shift_d='Shift')
SETA = dict(enter='enter', backspace='seta_esq')
FOGO, ROSA, FANT = ['#f0200f', '#c8432a', '#8c3a1c', '#5a2c20', '#140c0b'], ['#241f21', '#5a3a40', '#b5647a', '#f58aa5', '#ffa3ba'], ['#f0b9b2', '#d56d92', '#9088b5', '#4b5375', '#191d3a']
CORES = {
    'preto': dict(caixa='#1b1c1e', fila=['#1c1d1f'] * 5, estilo='rs'), 'branco': dict(caixa='#e9e9ea', fila=['#eeeeef'] * 5, estilo='rs'),
    'fogo': dict(caixa='#19191b', fila=FOGO, estilo='ds'), 'rosa': dict(caixa='#1b191a', fila=ROSA, estilo='ds'), 'fantasma': dict(caixa='#ebeaec', fila=FANT, estilo='ds'),
}
LUZ = [(0, '#5a00ff'), (.12, '#3a10ff'), (.25, '#0070ff'), (.38, '#00d0ff'), (.52, '#00ff80'), (.66, '#a0ff00'), (.8, '#ffc000'), (.92, '#ff5a00'), (1, '#ff2a00')]


def monta(cor='preto'):
    c = CORES[cor]; P = {}; claro = cor in ('branco', 'fantasma')
    pose = Pose(6.5, D); pose.dz = 10.6
    rs = c['estilo'] == 'rs'
    M = dict(caixa=material('abs', c['caixa'], .5, grao=.5, escala=150), placa=material('placa', '#dcdcde' if claro else '#101012', .5), luz=arco_iris('luz', LUZ, 1.1, W, '#404044', ilumina=4),
             letra=arco_iris('letra', LUZ, .95, W, '#6a6a6e') if rs else material('letra', '#fbf4f0', .45, emite=.25), clara=arco_iris('switch', LUZ, .7, W, '#404044', .15), haste=material('haste', '#7a3fd0', .35),
             borr=material('borracha', '#0c0c0d', .7), metal=material('metal', '#a9adb3', .3, 1.), marca=material('marca', '#7a4ad8', .4))
    fila = [material(f'pbt_{i}', h, .5, grao=.3, escala=170) for i, h in enumerate(c['fila'])]
    topo = 6.3
    P['caixa'] = caixa(W, D, 4.6, [(3.75, -2), (3.6, topo - .35), (3.25, topo), (1.1, topo), (.55, topo - .16), (.16, topo - .55), (0, topo - 1.1), (.5, -7.4, -19.1), (.75, -8.2, -19.9), (1.3, -8.8, -20.5), (2.2, -9.1, -20.8)], pose, 'caixa', M['caixa'])
    V, F = pele([np.c_[anel(W / 2, D / 2, W / 2 - 3.5, D / 2 - 3.5, 1.2, 6, 24, 12), np.full(96, -.9)]], False, True)
    P['placa'] = objeto('placa', pose(V), [f[::-1] for f in F], None, M['placa'])
    x0, y0 = (W - 15 * U) / 2, (D - 5 * U) / 2
    sw, ha = [], []
    for r, linha in enumerate(R_):
        x = x0; per, rec = PERFIL[r]
        for nome, w in linha:
            cx, cy = x + w * U / 2, y0 + (r + .5) * U; x += w * U
            esp = nome == 'espaco'
            t = Tecla(cx, cy, w, 5.7, per if not esp else (7.4, 8.3), rec if not esp else (2.3, .9, 3.3), .7 if not esp else .6, .95, 2.1, esp, .42)
            P[f'tecla_{nome}'] = objeto(f'tecla_{nome}', pose(t.malha()[0]), vira(t.malha())[1], None, fila[r]); arestas(P[f'tecla_{nome}'], 50)
            a, b = switch(cx, cy); sw.append(vira(a)); ha.append(vira(b))
            q = np.c_[anel(cx, cy, w * U / 2 - .02, U / 2 - .02, .3, 2, 1, 1), np.full(12, 1.2)]
            P[f'luz_{nome}'] = objeto(f'luz_{nome}', pose(q), [list(range(12))[::-1]], None, M['luz'])
            g = None
            if esp:
                g = simbolo('traco_longo') if rs else simbolo('traco_longo')
            elif nome in SETA:
                g = affinity.scale(simbolo(SETA[nome], .5), 1.15, 1.15, origin=(0, 0))
            elif nome == 'menu' and rs:
                g = affinity.scale(simbolo('menu'), 1.0, .8, origin=(0, 0))
            elif nome in NOME:
                g = letra(NOME[nome], 'varela-round-400.ttf', 2.45, 1.25, .1) if rs else letra(NOME[nome].upper(), 'montserrat-600.ttf', 2.15, 1.05)
                if nome.startswith('shift') and rs:
                    b = g.bounds; g = unary_union([affinity.translate(g, 2.2, 0), affinity.translate(simbolo('cima', .36), b[0] - .2, .1)])
            else:
                s_ = SIMB.get(nome, nome.upper())
                g = letra(s_, 'varela-round-400.ttf', 2.75, 1.2, .12) if rs else letra(s_.replace(' ', ''), 'montserrat-600.ttf', 2.55, 1.05)
            v, f = triangula(g)
            P[f'letra_{nome}'] = objeto(f'letra_{nome}', pose(t.na_frente(v + [cx, t.rampa() * .5])), f, None, M['letra'])
            if nome in 'fj':
                b = traco([(cx - 1.7, t.y1 - 1.9), (cx + 1.7, t.y1 - 1.9)], .55, 'round'); k = np.array(b.exterior.coords)[:-1]
                P[f'guia_{nome}'] = objeto(f'guia_{nome}', pose(np.vstack([t.em_cima(k, -.1), t.em_cima(k, .32)])), pele([np.zeros((len(k), 3))] * 2, False, True)[1], None, fila[r]); arestas(P[f'guia_{nome}'], 40)
    P['switches'] = objeto('switches', pose(soma(*sw)[0]), soma(*sw)[1], None, M['clara']); arestas(P['switches'], 40)
    P['hastes'] = objeto('hastes', pose(soma(*ha)[0]), soma(*ha)[1], None, M['haste']); arestas(P['hastes'], 40)
    # nome na parede da frente
    H = 2.6; g = [affinity.translate(letra('MONSG', 'montserrat-600.ttf', H, 1.15), 0, 0)]; x1 = g[0].bounds[2] + .8
    for i in range(2):
        g += [box(x1 + i * 3.4, y, x1 + i * 3.4 + 2.6, y + .5) for y in (-1.3, -.25, .8)]
    k = x1 + 6.8; g += [Polygon([(k, 1.3), (k + 1.2, 1.3), (k, .1)]), Polygon([(k, -.2), (k + 1.7, 1.3), (k + 2.9, 1.3), (k + 1.5, 0), (k + 2.9, -1.3), (k, -1.3)])]
    g = unary_union(g); b = g.bounds
    v, f = triangula(affinity.translate(g, W - 9.8 - b[2], 0))
    zt, zb = topo - 1.1, -7.2; tt = (zt - (v[:, 1] - .2)) / (zt - zb)
    P['marca'] = objeto('marca', pose(np.c_[v[:, 0], D - .55 * tt + .05, v[:, 1] - .2]), f, None, M['marca'])
    fundo(P, M, pose)
    return P


def fundo(P, M, pose):
    for i, (x, y, h0) in enumerate(((26, D - 13, 10.5), (W - 26, D - 13, 10.5), (26, 13, 19.2), (W - 26, 13, 19.2))):
        z = -h0; hh = 1.5
        A = [np.c_[p_ := anel(x, y, 13 - o, 3.6 - o, 2.5 - o, 5, 3, 1), np.full(28, z - dz + (p_[:, 1] - y) * .114)] for dz, o in ((0, 0), (hh - .4, 0), (hh, .4))]
        v, f = pele(A, False, True); P[f'pe_{i}'] = objeto(f'pe_{i}', pose(v), f, None, M['borr']); P[f'pe_{i}'].data.flip_normals(); arestas(P[f'pe_{i}'], 35)
    k = anel(52, 0, 4.6, 1.65, 1.6, 6, 2, 2); k2 = anel(52, 0, 4.2, 1.25, 1.2, 6, 2, 2)
    v, f = pele([np.c_[k[:, 0], np.full(len(k), y), k[:, 1] - 6] for y in (2, .2)] + [np.c_[k2[:, 0], np.full(len(k), y), k2[:, 1] - 6] for y in (.2, 4)], False, True)
    P['usb'] = objeto('usb', pose(v), f, None, M['metal']); arestas(P['usb'], 30)


if __name__ == '__main__':
    import sys
    from previas import principal, TECLADO
    principal('fun60', monta, sys.argv[1:], TECLADO)
