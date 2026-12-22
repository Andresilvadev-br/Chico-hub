"""HyperX Alloy Origins Core – 360,0 × 132,5 × 34,5 mm (medidas oficiais). O fundo é estimado."""
from teclado import *
from alloy60 import LUZ, FN, PERFIL as P60

W, D = 360., 132.5
ULT = [('ctrl_e', 1.25), ('win', 1.25), ('alt_e', 1.25), ('espaco', 6.25), ('alt_d', 1.25), ('fn', 1.25), ('menu', 1.25), ('ctrl_d', 1.25)]
PERFIL = [P60[0]] + P60
NOME = dict(esc='ESC', tab='TAB', caps='CAPS', shift_e='SHIFT', shift_d='SHIFT', enter='ENTER', ctrl_e='CTRL', ctrl_d='CTRL', alt_e='ALT', alt_d='ALT', fn='FN', ins='INS', home='HOME', pgup='PGUP', end='END', pgdn='PGDN', **{'del': 'DEL'})
DUAS = dict(prtsc=('PRINT', 'SCREEN'), scrlk=('SCROLL', 'LOCK'), pause=('PAUSE', 'BREAK'))
IC = dict(f1='cor_e', f2='cor', f3='cor_d', f6='anterior', f7='tocar', f8='proxima', f9='mudo', f10='vol_menos', f11='vol_mais', f12='jogo')
SETA = dict(cima=('tri_c', 'sol_mais'), baixo=('tri_b', 'sol_menos'), esq=('tri_e', None), dir=('tri_d', None))
CORES = {'preto': dict(alu='#232427', tecla='#151618')}
esc = lambda g, k, q=None: affinity.scale(g, k, q or k, origin=(0, 0))


def xis(alt):
    """O X alongado da marca, com a perna que se estica para a esquerda."""
    k = alt / 9.6
    g = unary_union([Polygon([(-3, 2.6), (-1.2, 2.6), (4.6, -5.4), (4, -5.4)]), Polygon([(6.2, 4.2), (5.1, 4.2), (-.6, -1.4), (-3, -2.5), (-9.5, -3.5), (-9.5, -3.9), (-2.8, -3.3), (.4, -1.9)]).buffer(0)])
    return esc(g, k)


def alvo():
    t = lambda *p: traco(p, .28, 'flat')
    b = box(-1.5, -1.5, 1.5, 1.5)
    return unary_union([b.difference(b.buffer(-.28)), letra('G', 'montserrat-600.ttf', 1.6), t((0, 1.5), (0, 2.3)), t((0, -1.5), (0, -2.3)), t((1.5, 0), (2.3, 0)), t((-1.5, 0), (-2.3, 0))])


def monta(cor='preto'):
    c = CORES[cor]
    pose = Pose(3.4, D); pose.dz = 10.2
    kit = Kit(pose, 6.1, .475, .5, 1.1); P = kit.P
    M = dict(alu=material('aluminio', c['alu'], .42, .4, grao=.1, escala=260), tecla=material('abs_tecla', c['tecla'], .5, grao=.18, escala=170), borr=material('borracha', '#0b0b0c', .7), base=material('base', '#161719', .5, grao=.4, escala=150), metal=material('metal', '#a9adb3', .3, 1.),
             marca=material('marca', '#08090a', .3), sinal=material('sinal', '#0a0a0b', .4), led=material('led', '#f2f4f6', .4, emite=.7))
    luz = arco_iris('luz', LUZ, .8, W, '#101010', inclina=.25, ilumina=13); let = arco_iris('letra', LUZ, 1., W, '#26262a', inclina=.25)
    # corpo baixo de alumínio: tampo plano, aresta suave e emenda na lateral
    P['aro'] = caixa(W, D, 5.6, [(9, 0), (1.5, 0), (.75, -.14), (.25, -.55), (0, -1.2), (0, -4.3), (.35, -4.45), (.35, -4.75), (0, -4.9), (.05, -6.6), (.5, -7.9), (1.6, -8.9), (3.4, -9.4), (6, -9.5)], pose, 'aro', M['alu'])
    V, F = pele([np.c_[anel(W / 2, D / 2, W / 2 - 8.9, D / 2 - 8.9, 1.4, 6, 24, 12), np.full(96, -.004)]], False, True)
    P['placa'] = objeto('placa', pose(V), [f[::-1] for f in F], None, M['alu'])
    x0 = (W - 18.25 * U) / 2; y0 = 7.1
    for n, x, y, w, r in alinha_tkl(x0, y0, 6.7, ULT):
        esp = n == 'espaco'
        t = kit.tecla(n, x, y, w, PERFIL[r][0] if not esp else (8.6, 9.6), PERFIL[r][1] if not esp else (1.7, 1.7, 3.1), M['tecla'], luz, .03, .55 if not esp else .5, esp, 7.6)
        L = lambda g, dy, s='', dx=0.: kit.legenda(f'letra_{n}{s}', t, g, dy, let, dx)
        if esp:
            g = affinity.skew(letra('H', FN, 2.7, 1.7, .1), 14); L(unary_union([affinity.translate(g, -2.6, 1.9), affinity.translate(xis(8.4), 2.4, .6)]), 8.)
        elif n in DUAS:
            for i, k in enumerate(DUAS[n]):
                L(letra(k, FN, 1.7, 1.12, .03), 4.6 + 2.45 * i, f'_{i}')
        elif n in NOME:
            L(letra(NOME[n], FN, 2.55 if n not in ('ins', 'home', 'pgup', 'del', 'end', 'pgdn') else 2.05, 1.12, .03), 4.7)
        elif n in SETA:
            a, b = SETA[n]; L(esc(simbolo(a), 1.5, 1.7), 5.2)
            if b:
                L(esc(simbolo(b), 1.75), 11.2, '_f')
        elif n == 'win':
            L(esc(simbolo('windows'), 1.25), 6.3)
        elif n == 'menu':
            L(esc(simbolo('menu'), 1.3, 1.15), 6.4)
        elif n == 'backspace':
            L(esc(simbolo('seta_esq'), 1.1), 4.8)
        elif n[0] == 'f' and n[1:].isdigit():
            L(letra(n.upper(), FN, 2.8, 1.12, .03), 5.2)
            if n in IC:
                g = {'mudo': lambda: unary_union([shapely.Point(0, 0).buffer(1.5).difference(shapely.Point(0, 0).buffer(1.2)), esc(simbolo('vol_menos').intersection(box(-3, -3, 0, 3)), 1.1), traco([(-1, -1), (1, 1)], .28)]), 'jogo': alvo}.get(IC[n], lambda: esc(simbolo(IC[n]), 2.6 if n in ('f1', 'f2', 'f3') else 1.45))()
                L(g, 11., '_f')
        elif n in SIMB or n == 'crase':
            L(letra('`~' if n == 'crase' else SIMB[n].replace(' ', ''), FN, 3.1, 1.12, .03), 5.4)
        else:
            L(letra(n.upper(), FN, 3.75, 1.1, .04), 5.7)
    kit.chaves(arco_iris('switch', LUZ, .75, W, '#2a2a2e', .1, .25, 7), material('haste', '#7a0d10', .4))
    # marca, luzes de aviso
    g = affinity.skew(letra('HYPER', FN, 4.3, 1.32, .14), 14)
    kit.plano('marca', unary_union([affinity.translate(g, -4.2, 1.6), affinity.translate(xis(9.6), 11.9, .6)]), 315.6, 80.8, .03, M['marca'])
    for i, (y, g) in enumerate(((77.2, alvo()), (84.4, letra('A', 'montserrat-600.ttf', 2.4)))):
        kit.plano(f'led_{i}', box(-1.05, -1.05, 1.05, 1.05), 346.9, y, .03, M['led']); kit.plano(f'sinal_{i}', esc(g, .85), 351.4, y, .03, M['sinal'])
    fundo(P, M, pose)
    return P


def fundo(P, M, pose):
    def placa(n, x, y, hw, hd, r, z0, hf, mat, ch=.4):
        """bloco com altura (atrás, na frente) abaixo de z0"""
        A = []
        for k, o in ((0, 0), (1, 0), (1, ch)):
            q = anel(x, y, hw - o, hd - o, r, 5, 4, 3); t = (q[:, 1] - y + hd) / 2 / hd
            A.append(np.c_[q, z0 - k * (hf[0] + (hf[1] - hf[0]) * t) - (ch if o else 0)])
        V, F = pele(A, False, True); P[n] = objeto(n, pose(V), F, None, mat); arestas(P[n], 35)
    placa('base', W / 2, D / 2, W / 2 - 5.8, D / 2 - 5.8, 4, -9.4, (.1, .1), M['base'], .1)
    for i, x in enumerate((46, W - 46)):
        placa(f'apoio_{i}', x, 27, 26, 19, 3, -9.4, (5.4, 2.9), M['base']); placa(f'pe_tras_{i}', x, 13, 13, 3.2, 2.8, -14.4, (.9, .7), M['borr']); placa(f'pe_frente_{i}', (28, W - 28)[i], D - 14, 12, 3.2, 2.8, -9.4, (.7, .6), M['borr'])
    k = anel(253, 0, 4.6, 1.65, 1.6, 6, 2, 2)
    V, F = pele([np.c_[k[:, 0], np.full(len(k), y), k[:, 1] - 4.6] for y in (2, -.05)], False, True); P['usb'] = objeto('usb', pose(V), F, None, M['metal']); arestas(P['usb'], 30)


if __name__ == '__main__':
    import sys
    from previas import principal, TKL
    principal('alloycore', monta, sys.argv[1:], TKL)
