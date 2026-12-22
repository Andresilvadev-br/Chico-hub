"""Redragon Kumara K552 (rainbow) – 354 × 123 × 37 mm (medidas publicadas em lojas e análises).

Altura das paredes (19,5 mm na frente, 25 mm atrás) e inclinação calculadas pelas quinas de duas fotos oficiais; fundo visto em foto oficial.
"""
from teclado import *

W, D = 354., 123.
ULT = [('ctrl_e', 1.25), ('win', 1.25), ('alt_e', 1.25), ('espaco', 6.25), ('alt_d', 1.25), ('fn', 1.25), ('menu', 1.25), ('ctrl_d', 1.25)]
PERFIL = [((11.2, 10.4), (2.75, 1.3, 3.)), ((11.2, 10.4), (2.75, 1.3, 3.)), ((8.9, 9.1), (2.75, 1.3, 3.1)), ((8., 9.), (2.75, 1.2, 3.3)), ((7.8, 9.6), (2.75, 1.1, 3.5)), ((7.8, 9.6), (2.75, 1.1, 3.5))]
# luz por fileira: cor da legenda e do brilho entre as teclas
COR = [('#ff1408', '#0a3cff'), ('#0f8cff', '#ff1c08'), ('#ff2a0a', '#00f030'), ('#18f050', '#ff2c08'), ('#ff8a08', '#5a28ff'), ('#e04cff', '#3a20ff')]
NOME = dict(esc='Esc', tab='Tab', caps='CapsLk', shift_e='Shift', shift_d='Shift', ctrl_e='Ctrl', ctrl_d='Ctrl', alt_e='Alt', alt_d='Alt', fn='Fn', prtsc='PrtSc', scrlk='ScrLk', pause='Pause', ins='Ins', home='Home', pgup='PgUp',
            end='End', pgdn='PgDn', **{'del': 'Del'})
CX = {**{k: f'L{k}' for k in '12345678'}, '9': 'LR1', '0': 'LR2', 'ins': 'M', 'home': 'LR', 'pgup': 'R', 'end': 'S'}
IC = dict(f1='pc', f2='lupa', f3='calc', f4='midia', f5='anterior', f6='proxima', f7='tocar', f8='parar', f9='mudo', f10='vol_menos', f11='vol_mais', f12='cadeado')
SETA = dict(cima=(90, 'W'), esq=(180, 'A'), baixo=(-90, 'S'), dir=(0, 'D'))
CORES = {'preto': dict(caixa='#232427', tecla='#1b1c1e')}
FN = 'chakra-petch-500.ttf'


def versal(t, alt, larg=1.12, peso=.06):
    """Primeira letra (e maiúsculas do meio) grandes, o resto em versalete."""
    x, g = 0, []
    for c in t:
        a = alt if c.isupper() else alt * .78
        k = letra(c.upper(), FN, a, larg, peso); b = k.bounds
        g.append(affinity.translate(k, x - b[0], (a - alt) / 2)); x += b[2] - b[0] + .5
    g = unary_union(g); b = g.bounds
    return affinity.translate(g, -(b[0] + b[2]) / 2, 0)


def icone(n):
    t = lambda *p: traco(p, .3)
    S = dict(pc=lambda: unary_union([box(-1.1, -.5, 1.1, 1).difference(box(-.8, -.2, .8, .7)), t((-1.5, -.9), (1.5, -.9))]), lupa=lambda: unary_union([shapely.Point(-.2, .2).buffer(.8).difference(shapely.Point(-.2, .2).buffer(.5)), t((.4, -.4), (1.1, -1.1))]),
             calc=lambda: box(-.9, -1.2, .9, 1.2).difference(unary_union([box(-.5, .3, .6, .8), box(-.5, -.8, .6, -.1)])), midia=lambda: unary_union([box(-1.9, -.7, -.2, .7).difference(unary_union([box(-1.6, -.2, -1.2, .3), box(-.9, -.2, -.5, .3)])), t((.5, -.7), (.5, .8), (1.5, .8), (1.5, -.5)), shapely.Point(.3, -.7).buffer(.32), shapely.Point(1.3, -.5).buffer(.32)]),
             parar=lambda: box(-.75, -.75, .75, .75), mudo=lambda: unary_union([affinity.scale(simbolo('vol_menos'), .001, .001), affinity.translate(affinity.scale(Polygon([(-1.2, .28), (-.75, .28), (-.1, .7), (-.1, -.7), (-.75, -.28), (-1.2, -.28)]), 1.3, 1.3), .5, 0), t((-1, -1), (1.1, 1))]),
             cadeado=lambda: unary_union([box(-.8, -1.1, .8, .2), LineString([(-.5, .2), (-.5, .75), (-.2, 1.1), (.2, 1.1), (.5, .75), (.5, .2)]).buffer(.16)]))
    return S[n]() if n in S else affinity.scale(simbolo(n), 1.15, 1.25, origin=(0, 0))


def monta(cor='preto'):
    c = CORES[cor]
    pose = Pose(np.degrees(np.arctan(5.5 / D)), D); pose.dz = 15.9
    kit = Kit(pose, 5.7, .45, .55, 1.); P = kit.P
    M = dict(caixa=material('abs', c['caixa'], .55, grao=.7, escala=170), tecla=material('abs_tecla', c['tecla'], .5, grao=.25, escala=170), placa=material('placa', '#26272a', .5, .3, grao=1.2, escala=70), borr=material('borracha', '#0c0c0d', .7),
             branco=material('letra_branca', '#eceef0', .45, emite=.35), marca=material('marca', '#c40a04', .45, emite=.12), haste=material('haste', '#1f4fd0', .4), led=material('led', '#ff2010', .3, emite=.6), apagado=material('sinal', '#08080a', .5), metal=material('parafuso', '#4a4c50', .35, 1.))
    luz = [arco_iris(f'luz_{i}', [(0, b), (1, b)], 1.1, W, '#080808', ilumina=34) for i, (a, b) in enumerate(COR)]
    leg = [arco_iris(f'letra_{i}', [(0, a), (1, a)], .72, W, '#0c0c0d') for i, (a, b) in enumerate(COR)]
    # caixa: parede quase reta, borda fina
    P['caixa'] = caixa(W, D, 2.6, [(1.35, -1.6), (1.35, 4.1), (1.2, 4.5), (.9, 4.6), (.45, 4.6), (.12, 4.4), (0, 4.), (0, 3.4), (1.55, -14.1, -19.6), (1.9, -14.6, -20.1), (2.6, -14.9, -20.4)], pose, 'caixa', M['caixa'])
    V, F = pele([np.c_[anel(W / 2, D / 2, W / 2 - 1.2, D / 2 - 1.2, 1.4, 6, 24, 12), np.full(96, -.9)]], False, True)
    P['placa'] = objeto('placa', pose(V), [f[::-1] for f in F], None, M['placa'])
    x0 = (W - 18.25 * U) / 2; y0 = 2.85
    for n, x, y, w, r in alinha_tkl(x0, y0, 3., ULT):
        esp = n == 'espaco'
        t = kit.tecla(n, x, y, w, PERFIL[r][0] if not esp else (8.2, 9.4), PERFIL[r][1] if not esp else (1.9, 1.3, 3.4), M['tecla'], luz[r], convexa=esp, cova=.6 if not esp else .5)
        L = lambda g, dy=4.55, dx=0., m=None, s='': kit.legenda(f'letra_{n}{s}', t, g, dy, m or leg[r], dx)
        if n in NOME:
            L(versal(NOME[n], 2.9 if r == 0 or len(NOME[n]) > 3 else 3.1, 1.12 if len(NOME[n]) < 5 or w > 1 else .86))
        elif n in SETA:
            a, k = SETA[n]
            s = Polygon([(1.6, 0), (0, 1.5), (0, .55), (-1.6, .55), (-1.6, -.55), (0, -.55), (0, -1.5)])
            L(affinity.rotate(s, a, origin=(0, 0)), dx=-2.5); L(letra(k, 'varela-round-400.ttf', 3.1), dx=2.5, m=M['branco'], s='_w')
            g = {'esq': 'tri_e', 'dir': 'tri_d'}.get(n)
            g = moldado(affinity.scale(simbolo(g), .9, 1.1), 4.6, 3.3, .36) if g else unary_union([affinity.translate(shapely.Point(0, 0).buffer(.95).difference(unary_union([shapely.Point(0, 0).buffer(.65).intersection(box(0, -2, 2, 2))])), -1.5, 0), affinity.translate(affinity.scale(simbolo('tri_c' if n == 'cima' else 'tri_b'), 1.2, 1.4), 1.4, 0)])
            L(g, 10.9, m=M['branco'], s='_f')
        elif n == 'win':
            L(affinity.scale(simbolo('windows'), .95, .95, origin=(0, 0)), 5.2); L(affinity.scale(icone('cadeado'), 1.1, 1.1), 11, 3.6, M['branco'], '_f')
        elif n == 'menu':
            L(affinity.scale(simbolo('menu'), 1, .85, origin=(0, 0)), 4.9)
        elif n in ('backspace', 'enter'):
            L(affinity.scale(simbolo('seta_esq' if n == 'backspace' else 'enter', .55), 1.45, 1.15, origin=(0, 0)))
        elif esp:
            L(traco([(-5.6, 0), (5.6, 0)], .6, 'flat'), 4.9)
        elif n in IC:
            L(letra(n.upper(), FN, 3.2, 1.25, .1))
        elif n in SIMB or n == 'crase':
            a, b = ('` ~' if n == 'crase' else SIMB[n]).split()
            L(unary_union([affinity.translate(letra(k, FN, 3., 1.3, .08), d, 0) for k, d in ((a, -2.), (b, 2.1))]))
        else:
            L(letra(n.upper(), FN, 3.5, 1.5, .12), 4.4)
        if n in IC:
            L(moldado(affinity.scale(icone(IC[n]), .85, .85, origin=(0, 0)), 5.4, 4.1, .4), 10.6, m=M['branco'], s='_f')
        if n in CX:
            L(moldado(letra(CX[n], 'montserrat-600.ttf', 1.75, 1.0 if len(CX[n]) < 3 else .82, .08), 5.4, 4.1, .4), 10.8, m=M['branco'], s='_f')
    kit.chaves(material('switch', '#26272a', .35), M['haste'])
    # placa do nome, luzes de aviso e parafuso
    xn, yn = x0 + 15.25 * U, y0 + U + 3. + 2 * U
    A = [np.c_[anel(xn + 1.5 * U, yn + U / 2, 1.5 * U - .4 - o, U / 2 - .6 - o, 1. - o * .5, 4, 6, 3), np.full(16 + 18, z)] for o, z in ((0, -.9), (0, 5.6), (.15, 6), (.5, 6.2))]
    V, F = vira(pele(A, False, True)); P['capa_nome'] = objeto('capa_nome', pose(V), F, None, M['caixa']); arestas(P['capa_nome'], 35)
    kit.plano('marca', desenho('redragon.json', 'nome'), xn + 1.26 * U, yn + U / 2, 6.24, M['marca'])
    for i, dy in enumerate((-2.9, 2.9)):
        kit.plano(f'led_{i}', LineString([(-.9, 0), (.9, 0)]).buffer(.75), xn + 48.6, yn + U / 2 + dy, 6.24, M['led'])
        g = letra('A', 'montserrat-600.ttf', 2.1) if i == 0 else unary_union([traco([(0, 1.1), (0, -.3)], .45), Polygon([(-.9, -.1), (.9, -.1), (0, -1)]), traco([(-1, -1.3), (1, -1.3)], .35)])
        kit.plano(f'sinal_{i}', moldado(g, 4.3, 4.3, .35), xn + 53.2, yn + U / 2 + dy, 6.24, M['apagado'])
    k = shapely.Point(0, 0).buffer(1.9, 24)
    kit.plano('parafuso', k.difference(unary_union([box(-1.1, -.2, 1.1, .2), box(-.2, -1.1, .2, 1.1)])), x0 + 1.18 * U, y0 + 6.3, -.8, M['metal'])
    fundo(P, M, pose)
    return P


def fundo(P, M, pose):
    """Pés dobráveis atrás, borrachas na frente e tampa do cabo, como na foto oficial do fundo."""
    zf = lambda y: -20.4 + 5.5 * y / D
    def placa(n, x, y, hw, hd, r, dz, mat, ch=.3):
        A = [np.c_[(q := anel(x, y, hw - o, hd - o, r, 5, 3, 1)), zf(q[:, 1]) - h] for h, o in ((-.3, 0), (dz - ch, 0), (dz, ch))]
        V, F = pele(A, False, True); P[n] = objeto(n, pose(V), F, None, mat); arestas(P[n], 35)
    for i, x in enumerate((42, W - 42)):
        placa(f'pe_dobravel_{i}', x, 24, 11, 13, .8, .5, M['caixa']); placa(f'pe_ponta_{i}', x, 13.5, 11, 2.4, .8, 1.0, M['borr'])
        placa(f'pe_frente_{i}', (20, W - 20)[i], D - 9, 11, 3, 2.9, 1.0, M['borr'])
    placa('tampa_cabo', W / 2, 12, 27, 9, .8, .35, M['caixa'])
    # cabo fixo com reforço
    s, c = np.sin, np.cos; a = np.linspace(0, 2 * np.pi, 20, endpoint=False); A = []
    for y, r in [(2, 3.6)] + [(-1.5 * i - d, 3.5 - i * .22 - q) for i in range(7) for d, q in ((0, 0), (.9, 0), (.95, .5), (1.45, .5))] + [(-11, 1.9), (-46, 1.9)]:
        A.append(np.c_[W / 2 + r * c(a), np.full(20, y), -9 + r * s(a) - max(0, -y - 8) ** 1.5 * .035])
    V, F = pele(A, False, False); P['cabo'] = objeto('cabo', pose(V), F, None, M['borr']); arestas(P['cabo'], 40)


if __name__ == '__main__':
    import sys
    from previas import principal, TKL
    principal('k552', monta, sys.argv[1:], TKL)
