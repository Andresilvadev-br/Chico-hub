"""Logitech G PRO X SUPERLIGHT (primeira geração) – 125,0 × 63,5 × 40,0 mm (medidas oficiais).

Mesma carcaça do Superlight 2, conferida por contorno e fotos; as diferenças estão em superlight2.monta(um=True).
"""
import superlight2 as s2

CORES = {k: s2.CORES[k] for k in ('preto', 'branco', 'rosa')}


def monta(cor='preto'):
    return s2.monta(cor, um=True)


if __name__ == '__main__':
    import sys
    from previas import principal
    principal('superlight1', monta, sys.argv[1:])
