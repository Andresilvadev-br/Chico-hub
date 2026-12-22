"""Leva um modelo para o aplicativo: python exporta.py <modelo> <pasta>

Grava <modelo>.glb (uma cor, peças com nome) e <modelo>.json (cores de cada versão por material).
As luzes ficam de fora: o aplicativo só mostra cor de luz quando o aparelho informa uma.
"""
import importlib
import json
import os
import sys
from nucleo import *

FORA = ('luz_', 'cabo', 'sensor_luz')


def hexa(c):
    f = lambda v: 12.92 * v if v <= .0031308 else 1.055 * v ** (1 / 2.4) - .055
    return '#' + ''.join(f'{round(255 * min(1, max(0, f(v)))):02x}' for v in c[:3])


def cores():
    d = {}
    for m in bpy.data.materials:
        if not m.users or not m.node_tree:
            continue
        b = m.node_tree.nodes.get('Principled BSDF')
        if b is None:
            continue
        v = lambda k: b.inputs[k].default_value
        d[m.name] = dict(cor=hexa(v('Base Color')), rug=round(v('Roughness'), 2), metal=round(v('Metallic'), 2), luz=bool(b.inputs['Emission Color'].links))
        if not d[m.name]['luz'] and v('Emission Strength') > 0:
            d[m.name]['brilho'] = round(v('Emission Strength'), 2)
    return d


def main(nome, pasta):
    m = importlib.import_module(nome)
    saida = {}
    for i, cor in enumerate(reversed(list(m.CORES))):                # a primeira cor da lista fica por último e vai para o arquivo
        limpa()
        for x in list(bpy.data.materials):
            bpy.data.materials.remove(x)
        P = m.monta(cor)
        saida[cor] = cores()
    for n, o in list(P.items()):
        if n.startswith(FORA):
            bpy.data.objects.remove(o)
        else:
            o.name = n
    for x in bpy.data.materials:                                     # só o nome importa: a cor vem do json
        x.use_nodes = True
    os.makedirs(pasta, exist_ok=True)
    bpy.ops.export_scene.gltf(filepath=os.path.join(pasta, nome + '.glb'), export_format='GLB', export_apply=True, export_yup=True, export_texcoords=False, export_animations=False, export_image_format='NONE', export_cameras=False, export_lights=False)
    json.dump({k: saida[k] for k in m.CORES}, open(os.path.join(pasta, nome + '.json'), 'w'), separators=(',', ':'))
    print(nome, len([o for o in bpy.data.objects if o.type == 'MESH']), 'peças')


if __name__ == '__main__':
    main(*sys.argv[1:3])
