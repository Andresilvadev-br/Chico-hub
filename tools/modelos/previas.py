"""Prévias renderizadas: python superlight2.py <pasta> <vista,vista…> [cor] [larg] [amostras] [prévia ortográfica: --orto]"""
import os
import time
from nucleo import *

# vista: (posição da câmera em cm, alvo, lente)
VISTAS = {
    'oficial_m800': ((15, -19, 21), (0, 6.2, 1.4), 80),
    'canto': ((15, -17, 9), (.8, .7, 1.3), 120),
    'frente34': ((17, -25, 19), (0, 6.1, 1.3), 80),
    'frente34e': ((-19, -23, 17), (0, 6.1, 1.3), 80),
    'tras34': ((-20, 31, 17), (0, 6.3, 1.5), 80),
    'baixa': ((-27, -17, 5.5), (0, 6, 1.6), 82),
    'frente': ((0, -33, 6), (0, 3, 1.7), 92),
    'catalogo': ((-21, -14, 27), (0, 6, 1.3), 84),
    'explodida': ((22, -33, 17), (0, 6, 5.1), 66),
    'detalhe': ((8, -9, 13), (0, 2.6, 2.4), 80),
    'topo': ((0, 6.25, 60), (0, 6.25, 0), 0),
    'esquerda': ((60, 6.25, 2), (0, 6.25, 2), 0),
    'direita': ((-60, 6.25, 2), (0, 6.25, 2), 0),
    'baixo': ((0, 6.25, -60), (0, 6.25, 0), 0),
    'baixo34': ((-15, -14, -22), (0, 6.2, 1), 78),
}


def abre(P, k):
    """Vista explodida: cada peça sai pelo próprio eixo de montagem."""
    sai = {'tecla_': (0, -.6, 7.4), 'roda_': (0, -.3, 5.2), 'lateral_': (2.6, 0, 4.4), 'casco': (0, 0, 3.6), 'led': (0, 0, 4.6), 'marca': (0, 0, 3.6),
           'usb_': (0, -1.6, 3.3), 'botao_': (2.6, 0, 4.4), 'botao_dpi': (0, -.4, 9.2), 'botao_modo': (0, 0, 0), 'friso': (0, 0, 5.4), 'traseira': (0, 1.2, 4.4), 'lateral_direita': (-3, 0, 2.2), 'lateral_esquerda': (2.2, 0, 2.2), 'queixo': (0, -1.8, 2), 'miolo': (0, 0, 1.6), 'marca_tampa': (0, 0, 0), 'marca_base': (0, 0, 0)}
    for n, o in P.items():
        d = max((c for c in sai if n.startswith(c)), key=len, default=None)
        o.location = [v * k for v in sai[d]] if d else (0, 0, 0)


def principal(nome, monta, args):
    pasta, vistas = args[0], args[1].split(',')
    cor = args[2] if len(args) > 2 else None
    larg = int(args[3]) if len(args) > 3 else 1200
    am = int(args[4]) if len(args) > 4 else 48
    limpa()
    t = time.time()
    P = monta(cor) if cor else monta()
    tris = sum(len(o.data.polygons) for o in P.values())
    v = np.array([o.matrix_world @ w.co for o in P.values() for w in o.data.vertices]) / ESC
    print(f'{nome}: {len(P)} peças, {tris} faces, {time.time() - t:.1f}s, medida total', (v.max(0) - v.min(0)).round(1), flush=True)
    os.makedirs(pasta, exist_ok=True)
    for v in vistas:
        for o in list(bpy.data.objects):
            if o.type in ('LIGHT', 'CAMERA') or o.name.startswith('chao'):
                bpy.data.objects.remove(o)
        baixo = v.startswith('baixo')
        pos, alvo, lente = VISTAS[v]
        sc = estudio(chao=not baixo and lente > 0)
        if baixo:                                             # luz de baixo para mostrar o fundo
            for n, p, tam, e in (('b1', (-10, -12, -30), (26, 14), 2400), ('b2', (20, 26, -24), (8, 26), 1500)):
                l = bpy.data.lights.new(n, 'AREA'); l.shape = 'RECTANGLE'; l.size, l.size_y = tam; l.energy = e
                o = bpy.data.objects.new(n, l); sc.collection.objects.link(o); o.location = p; olha(o, (0, 6, 0))
        abre(P, 1 if v == 'explodida' else 0)
        camera(pos, alvo, lente or 85, 14.2 if not lente else None)
        cam = sc.camera
        if v == 'topo':
            cam.rotation_euler = (0, 0, math.pi)              # frente do mouse para cima
        if v == 'baixo':
            cam.rotation_euler = (math.pi, 0, 0)
        if lente == 0:                                        # vistas técnicas: luz pareada para comparar com a foto
            sc.world.node_tree.nodes['Background'].inputs[1].default_value = .75
        alt = larg * 3 // 4 if lente or v in ('esquerda', 'direita') else larg
        t = time.time()
        tira(os.path.join(pasta, f'{nome}_{v}{"_" + cor if cor else ""}.png'), larg, alt, am)
        print(v, f'{time.time() - t:.0f}s', flush=True)
