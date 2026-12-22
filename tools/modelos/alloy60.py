"""HyperX Alloy Origins 60 – 296,0 × 105,5 × 36,9 mm (medidas oficiais).

Moldura baixa de alumínio, teclas "flutuando", switches transparentes, legenda em cima e função na rampa da frente.
"""
from teclado import *

W, D = 296., 105.5
R_ = ANSI60 + [[('ctrl_e', 1.25), ('win', 1.25), ('alt_e', 1.25), ('espaco', 6.25), ('alt_d', 1.25), ('menu', 1.25), ('ctrl_d', 1.25), ('fn', 1.25)]]
PERFIL = [((11.3, 10.6), (2.5, 1.9, 2.1)), ((8.9, 9.4), (2.5, 1.9, 2.4)), ((8., 9.3), (2.5, 1.7, 2.7)), ((7.8, 10.), (2.5, 1.5, 3.)), ((7.8, 9.8), (2.5, 1.7, 3.1))]
FRENTE = dict(zip([f for f in '1234567890'] + ['menos', 'igual'], [f'F{i}' for i in range(1, 13)]))
FRENTE.update(backspace='DEL', o='INS', p='PG UP', abre='HOME', fecha='PRTSC', ponto_virg='PG DN', aspas='END', esc='` ~')
ICONE = dict(i='modo', g='sol_menos', h='sol_mais', j='cor_e', k='cor', l='cor_d', v='anterior', b='tocar', n='proxima', m='jogo', virgula='vol_menos', ponto='vol_mais', barra='tri_c', alt_d='tri_e', menu='tri_b', ctrl_d='tri_d')
GRANDE = dict(esc='ESC', ctrl_e='CTRL', ctrl_d='CTRL', alt_e='ALT', alt_d='ALT', fn='FN')
SIMBOLO = dict(tab='tab', caps='baixo', shift_e='cima', shift_d='cima', enter='enter', backspace='seta_esq', win='windows', menu='menu', espaco='espaco')
CORES = {'preto': dict(alu='#1d1e21', tecla='#151618', base='#101113')}
LUZ = [(0, '#ff1500'), (.12, '#ff7a00'), (.24, '#ffd000'), (.36, '#25e000'), (.5, '#00e0c0'), (.62, '#0060ff'), (.74, '#5a10ff'), (.87, '#ff00d0'), (1, '#ff0030')]
FN = 'chakra-petch-500.ttf'


def monta(cor='preto'):
    c = CORES[cor]; P = {}
    pose = Pose(5., D); pose.dz = 12.7
    M = dict(alu=material('aluminio', c['alu'], .38, .35, grao=.12, escala=260), tecla=material('pbt', c['tecla'], .52, grao=.22, escala=170), placa=material('placa', '#1b1c1f', .38),
             luz=arco_iris('luz', LUZ, .8, W, '#101010', inclina=.25, ilumina=9), letra=arco_iris('letra', LUZ, 1., W, '#3a3a3c', inclina=.25), frente=material('letra_frente', '#d9dadc', .5),
             clara=arco_iris('switch', LUZ, .75, W, '#2a2a2e', .1, .25, 7), haste=material('haste', '#7a0d10', .4), borr=material('borracha', '#0b0b0c', .7), metal=material('metal', '#a9adb3', .3, 1.), marca=material('marca', '#d9dadc', .4))
    P['moldura'] = caixa(W, D, 6.2, [(5.3, -1.6), (5.1, .5), (4.7, .95), (4.2, 1.05), (3.4, .95), (.7, -1.9), (.2, -2.5), (.1, -3.5), (.12, -4.2), (.6, -4.35), (.6, -4.75), (.05, -4.95), (0, -6.2),
                                                 (.25, -8.2), (1.1, -9.9), (2.6, -11), (4.6, -11.6), (7.5, -11.8)], pose, 'moldura', M['alu'])
    V, F = pele([np.c_[anel(W / 2, D / 2, W / 2 - 4.9, D / 2 - 4.9, 1.4, 6, 24, 12), np.full(24 + 72, -.9)]], False, True)
    P['placa'] = objeto('placa', pose(V), [f[::-1] for f in F], None, M['placa'])
    x0, y0 = (W - 15 * U) / 2, (D - 5 * U) / 2
    sw, ha = [], []
    for r, fila in enumerate(R_):
        x = x0; per, rec = PERFIL[r]
        for nome, w in fila:
            cx, cy = x + w * U / 2, y0 + (r + .5) * U; x += w * U
            esp = nome == 'espaco'
            t = Tecla(cx, cy, w, 6.1, per if not esp else (8.6, 9.6), rec if not esp else (1.7, 1.7, 3.1), .55 if not esp else .5, .5, 1.1, esp)
            P[f'tecla_{nome}'] = objeto(f'tecla_{nome}', pose(t.malha()[0]), vira(t.malha())[1], None, M['tecla']); arestas(P[f'tecla_{nome}'], 50)
            a, b = switch(cx, cy); sw.append(vira(a)); ha.append(vira(b))
            q = np.c_[anel(cx, cy, 8.3, 8.3, .8, 2, 1, 1), np.full(12, -.7)]
            P[f'luz_{nome}'] = objeto(f'luz_{nome}', pose(q), [list(range(12))[::-1]], None, M['luz'])
            # legenda de cima
            if nome in SIMBOLO:
                g = affinity.scale(simbolo(SIMBOLO[nome]), 1.08, 1.08, origin=(0, 0)); yl = 5.9 if nome not in ('win', 'menu') else 6.3
                yl = 4.9 if esp else yl
            elif nome in GRANDE:
                g = letra(GRANDE[nome], FN, 2.95, 1.12); yl = 5.4
            elif nome in SIMB:
                a_, b_ = SIMB[nome].split(); g = letra(a_ + b_, FN, 3.1, 1.12); yl = 5.4
            else:
                g = letra(nome.upper(), FN, 3.75, 1.1); yl = 5.8
            v, f = triangula(affinity.scale(g, 1, -1, origin=(0, 0)))
            P[f'letra_{nome}'] = objeto(f'letra_{nome}', pose(t.em_cima(v + [cx, y0 + r * U + yl])), f, None, M['letra'])
            # função na frente
            g = letra(FRENTE[nome], FN, 1.25, 1.55) if nome in FRENTE else simbolo(ICONE[nome]) if nome in ICONE else None
            if g is not None:
                v, f = triangula(affinity.scale(g, 1.0, 1.35, origin=(0, 0)))
                P[f'funcao_{nome}'] = objeto(f'funcao_{nome}', pose(t.na_frente(v + [cx, t.rampa() * .62])), f, None, M['frente'])
                f_ = P[f'funcao_{nome}']
            if nome in 'fj':
                b = traco([(cx - 1.9, t.y1 - 1.5), (cx + 1.9, t.y1 - 1.5)], .6, 'round'); k = np.array(b.exterior.coords)[:-1]
                P[f'guia_{nome}'] = objeto(f'guia_{nome}', pose(np.vstack([t.em_cima(k, -.1), t.em_cima(k, .32)])), pele([np.zeros((len(k), 3))] * 2, False, True)[1], None, M['tecla']); arestas(P[f'guia_{nome}'], 40)
            if esp:                                                     # marca na frente da barra de espaço
                g = affinity.skew(letra('HYPER', FN, 1.75, 1.55, .06), 14); x1 = g.bounds[2]
                X = unary_union([traco([(x1 + .1, 1.0), (x1 + 3.4, -1.5), (x1 + 4.6, -1.5)], .42), traco([(x1 + 4.3, 1.35), (x1 + .2, -1.25)], .5)])
                v, f = triangula(affinity.translate(unary_union([g, X]), 0, 0))
                P['marca'] = objeto('marca', pose(t.na_frente(v + [cx + 29.5, t.rampa() * .55])), f, None, M['marca'])
    P['switches'] = objeto('switches', pose(soma(*sw)[0]), soma(*sw)[1], None, M['clara']); arestas(P['switches'], 40)
    P['hastes'] = objeto('hastes', pose(soma(*ha)[0]), soma(*ha)[1], None, M['haste']); arestas(P['hastes'], 40)
    fundo(P, M, pose)
    return P


def fundo(P, M, pose):
    """Silhueta de baixo vista na foto lateral: cunha traseira e quatro pés. O desenho do fundo não aparece em foto oficial."""
    def bloco(nome, x, w, ys, zt, mat):
        A = []
        for dz, o in ((0, 0), (.85, 0), (1, .5)):
            p = anel(x, (ys[0] + ys[1]) / 2, w / 2 - o, (ys[1] - ys[0]) / 2 - o, 3 - o, 5, 4, 4)
            t = (p[:, 1] - ys[0]) / (ys[1] - ys[0])
            A.append(np.c_[p, -11.6 - dz * (zt[0] + (zt[1] - zt[0]) * t)])
        v, f = pele(A, False, True); P[nome] = objeto(nome, pose(v), f[:], None, mat); arestas(P[nome], 35)
        P[nome].data.flip_normals()
    for i, x in enumerate((58, W - 58)):
        bloco(f'apoio_{i}', x, 58, (9, 60), (6.4, .5), M['alu'])
        bloco(f'pe_tras_{i}', x, 30, (10.5, 17), (7.7, 6.9), M['borr'])
        bloco(f'pe_frente_{i}', (22, W - 22)[i], 22, (D - 21, D - 14), (1.2, 1.2), M['borr'])
    k = anel(61, 0, 4.6, 1.65, 1.6, 6, 2, 2); k2 = anel(61, 0, 4.2, 1.25, 1.2, 6, 2, 2)
    v, f = pele([np.c_[k[:, 0], np.full(len(k), y), k[:, 1] - 7.3] for y in (1, -.15)] + [np.c_[k2[:, 0], np.full(len(k), y), k2[:, 1] - 7.3] for y in (-.15, 4)], False, True)
    P['usb'] = objeto('usb', pose(v), f, None, M['metal']); arestas(P['usb'], 30)


if __name__ == '__main__':
    import sys
    from previas import principal, TECLADO
    principal('alloy60', monta, sys.argv[1:], TECLADO)
