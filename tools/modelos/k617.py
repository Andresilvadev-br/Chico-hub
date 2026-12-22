"""Redragon Fizz K617 – 296 × 106 × ~35 mm (medidas publicadas em lojas; a loja da marca arredonda para 11,5 × 3,9 × 1,4 pol).

Paredes (16 mm na frente, 25 mm atrás) calculadas pelas quinas da foto oficial; o fundo é estimado.
"""
from teclado import *

W, D = 296., 106.
ULT = [('ctrl_e', 1.25), ('win', 1.25), ('alt_e', 1.25), ('espaco', 6.25), ('alt_d', 1.25), ('fn', 1.25), ('menu', 1.25), ('ctrl_d', 1.25)]
PERFIL = [None, ((11., 9.9), (2.75, 1.3, 3.2)), ((8.9, 8.7), (2.75, 1.2, 3.3)), ((7.8, 8.6), (2.75, 1.2, 3.4)), ((7.5, 9.1), (2.75, 1.1, 3.5)), ((7.5, 9.1), (2.75, 1.1, 3.5))]
NOME = dict(esc='Esc', tab='Tab', caps='CapsLk', shift_e='Shift', shift_d='Shift', ctrl_e='Ctrl', ctrl_d='Ctrl', win='Win', alt_e='Alt', alt_d='Alt', fn='Fn')
SEG = dict(zip(list('1234567890') + ['menos', 'igual'], [f'F{i}' for i in range(1, 13)]))
SEG2 = dict(abre='INSERT', fecha='DELETE', ponto_virg='HOME', aspas='END', ponto='PGUP', barra='PGDN')
SETA = dict(w=90, a=180, s=-90, d=0)
MOD = {'esc', '5', '6', '7', '8', 'backspace', 'enter', 'caps', 'shift_e', 'shift_d', 'ctrl_e', 'win', 'alt_e', 'alt_d', 'fn', 'menu', 'ctrl_d'}
CORES = {'rosa': dict(caixa='#e59cb0', aba='#ecebec', tecla='#e39bb0', mod='#eeeeef', leg='#4d4448', marca='#f4f2f3'), 'branco': dict(caixa='#cfd3dc', aba='#e6e8ec', tecla='#eceef0', mod='#8a91a1', leg='#50535c', marca='#8a91a1'),
         'preto': dict(caixa='#17181a', aba='#131416', tecla='#18191b', mod='#18191b', leg='#e4e6e8', marca=None)}
LUZ = [(0, '#2a40ff'), (.14, '#00b8ff'), (.3, '#20f0a0'), (.42, '#ffe000'), (.56, '#ff3a10'), (.7, '#ff9a00'), (.8, '#e8f000'), (.9, '#00e0b0'), (1, '#3050ff')]
FT = 'varela-round-400.ttf'


def seta(e=.32):
    return unary_union([traco([(-1.3, 0), (1, 0)], e, 'flat'), Polygon([(1.6, 0), (.5, .62), (.5, -.62)])])


def monta(cor='rosa'):
    c = CORES[cor]; escuro = cor == 'preto'
    pose = Pose(np.degrees(np.arctan(9 / D)), D); pose.dz = 11.2
    kit = Kit(pose, 6.0, .42, .8, 1.7); P = kit.P
    M = dict(caixa=material('abs', c['caixa'], .42, grao=.12, escala=220), aba=material('aba', c['aba'], .4, grao=.1, escala=220), tecla=material('pbt', c['tecla'], .42, grao=.12, escala=200), mod=material('pbt_mod', c['mod'], .42, grao=.12, escala=200),
             placa=material('placa', '#101113' if escuro else '#5c5a5e', .5), leg=material('letra_fixa', c['leg'], .5), borr=material('borracha', '#0c0c0d' if escuro else '#c8c8cc', .7), escuro=material('escuro', '#0a0a0b', .6), metal=material('metal', '#a9adb3', .3, 1.))
    luz = arco_iris('luz', LUZ, 1.05 if escuro else .22, W, '#303034', ilumina=3 if not escuro else 16)
    let = arco_iris('letra', LUZ, .13 if not escuro else .95, W, c['leg'])
    topo = 6.5
    P['caixa'] = caixa(W, D, 2.4, [(1.35, 3), (1.35, topo - .1), (1.2, topo), (.5, topo), (.15, topo - .12), (0, topo - .45), (.7, topo - 15.4, topo - 24.4), (.95, topo - 15.8, topo - 24.8), (1.6, topo - 16, topo - 25)], pose, 'caixa', M['caixa'])
    P['aba'] = caixa(W, D, 2.4, [(4.6, -1.6), (4.5, topo - .75), (4.15, topo - .35), (1.5, topo - .3), (1.42, topo - .5), (1.42, 3)], pose, 'aba', M['aba'])
    # a abertura das teclas tem cantos bem redondos
    V, F = pele([np.c_[anel(W / 2, D / 2, W / 2 - 4, D / 2 - 4, 1.4, 6, 24, 12), np.full(96, -.9)]], False, True)
    P['placa'] = objeto('placa', pose(V), [f[::-1] for f in F], None, M['placa'])
    for n, x, y, w, r in alinha60((W - 15 * U) / 2, (D - 5 * U) / 2, ULT):
        esp = n == 'espaco'; mat = M['mod'] if n in MOD else M['tecla']
        t = kit.tecla(n, x, y, w, PERFIL[r][0] if not esp else (7.9, 9.), PERFIL[r][1] if not esp else (2.2, 1.2, 3.5), mat, luz, 1.2, .65 if not esp else .55, esp, w * U / 2 - .1 if w == 1 else 9.4)
        L = lambda g, dy=4.2, m=None, s='', dx=0.: kit.legenda(f'letra_{n}{s}', t, g, dy, m or let, dx)
        if esp:
            L(traco([(-6, 0), (6, 0)], .55, 'flat'), 3.9); L(moldado(affinity.scale(simbolo('sol_mais'), .7, .7), 3.6, 2.8, .26), 9.6, M['leg'], '_f')
        elif n in NOME:
            L(letra(NOME[n], FT, 2.75, 1.05, .05))
        elif n in ('backspace', 'enter'):
            L(affinity.scale(simbolo('seta_esq' if n == 'backspace' else 'enter', .42), 1.45, .95, origin=(0, 0)))
        elif n == 'menu':
            L(unary_union([box(-2.1, y_ - .2, 1.3 - .5 * i, y_ + .2) for i, y_ in enumerate((1.1, 0, -1.1))] + [Polygon([(.6, .1), (2.5, -.7), (1.6, -.95), (1.3, -1.8)])]))
        elif n in SIMB:
            a, b = SIMB[n].split()
            L(unary_union([affinity.translate(letra(a, FT, 3.1, 1.1, .1), -2.2, 0), affinity.translate(letra(b, FT, 2.6 if b not in '*^' else 2.9, 1., .08), 2.3, 0)]))
        else:
            L(letra(n.upper(), FT, 3.3, 1.08, .12))
        g = None
        if n in SEG:
            g = letra(SEG[n], FT, 2.3, .98)
        elif n in SEG2:
            g = letra(SEG2[n], FT, 1.45, 1.)
        elif n in SETA:
            g = affinity.rotate(seta(), SETA[n], origin=(0, 0))
        elif n == 'esc':
            g = unary_union([affinity.translate(moldado(letra('R', FT, 1.6), 3.8, 2.7, .26), 0, -.6), affinity.translate(letra('`', FT, 2.2), -1.3, 2.), affinity.translate(letra('~', FT, 2.2), 1., 1.9)])
        elif n in 'm' or n == 'virgula' or n == 'alt_d':
            g = moldado({'m': lambda: affinity.scale(simbolo('sol_menos'), .7, .7), 'virgula': lambda: affinity.scale(simbolo('tri_e'), .7, .9), 'alt_d': lambda: letra('M', FT, 1.5)}[n](), 3.7, 2.8, .26)
        if g is not None:
            L(g, 10.7, M['leg'], '_f')
    kit.chaves(material('switch', '#c9cdd4' if not escuro else '#33353a', .25), material('haste', '#d8140c', .4))
    if c['marca']:                                    # emblema na parede da frente, à direita
        v, f = triangula(affinity.scale(desenho('redragon.json', 'dragao'), 1, -1, origin=(0, 0)))
        yy = 8.; b = yy + v[:, 1]
        P['marca'] = objeto('marca', pose(np.c_[v[:, 0] + 254.5 + 9.5, D - .7 * b / 15.4 + .04, topo - .45 - b]), f, None, material('marca', c['marca'], .45))
    lado(P, M, pose, topo)
    return P


def lado(P, M, pose, topo):
    """Entrada USB-C na lateral esquerda e apoios (fundo estimado)."""
    y0, z0 = 25, topo - 13.
    def furo(n, hw, hd, r, xs, mat, fecha):
        k = anel(0, 0, hw, hd, r, 6, 2, 2)
        V, F = pele([np.c_[np.full(len(k), x), y0 + k[:, 0], z0 + k[:, 1]] for x in xs], False, fecha); P[n] = objeto(n, pose(V), F, None, mat); arestas(P[n], 30)
    furo('usb_borda', 6.6, 3.9, 3.6, (.2, .1, .55), M['caixa'], False); furo('usb_fundo', 5.9, 3.2, 3.1, (.1, .12), M['escuro'], True); furo('usb', 4.4, 1.55, 1.5, (.12, -.05), M['metal'], False); furo('usb_vao', 4.1, 1.25, 1.2, (-.04, -.03), M['escuro'], True)
    zf = lambda y: topo - 25 + 9 * y / D
    for i, (x, y) in enumerate(((24, 11), (W - 24, 11), (24, D - 11), (W - 24, D - 11))):
        A = [np.c_[(q := anel(x, y, 11 - o, 3.2 - o, 3, 5, 3, 1)), zf(q[:, 1]) - h] for h, o in ((-.3, 0), (.9, 0), (1.2, .3))]
        V, F = pele(A, False, True); P[f'pe_{i}'] = objeto(f'pe_{i}', pose(V), F, None, M['borr']); arestas(P[f'pe_{i}'], 35)


if __name__ == '__main__':
    import sys
    from previas import principal, TECLADO
    principal('k617', monta, sys.argv[1:], TECLADO)
