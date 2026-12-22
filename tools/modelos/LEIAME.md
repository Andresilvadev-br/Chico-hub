# Modelos 3D procedurais

Mouses modelados por código no Blender (`bpy`, só CPU), peça por peça, a partir das
medidas oficiais e de medições feitas nas fotos dos fabricantes.

    python -m venv v && v/bin/pip install bpy numpy scipy shapely matplotlib
    v/bin/python superlight2.py saida frente34,topo,explodida branco 1400 24
    v/bin/python m800pro.py saida oficial_m800,tras34 preto 1400 24

- `nucleo.py` – superfície do corpo, recorte de peças (espessura, borda e folga), materiais, estúdio.
- `previas.py` – câmeras e vista explodida.
- `teclado.py` – gerador de teclados: tecla, legenda, luz e switch são peças próprias (`tecla_a`, `letra_a`, `luz_a`…).
- `familias.json` – aparelhos que dividem a mesma carcaça e como isso foi conferido.
- `exporta.py` – leva um modelo para o aplicativo (`.glb` com peças nomeadas + `.json` com as cores). Depois de exportar,
  reduza com `npx @gltf-transform/cli`: `weld`, `simplify --ratio 0 --error 0.00004` (mouses) ou `0.0004` (teclados),
  `dedup --materials false`, `quantize --quantize-position 14 --quantize-normal 10`, e grave em `apps/desktop/src/assets/modelos`.
- `redragon.json` – contorno dos emblemas da Redragon (peças `marca`, removíveis; a marca é do fabricante).
- `fontes/` – fontes livres (OFL) usadas nas legendas, com as licenças.
- Um arquivo por aparelho: só números medidos e a lista de peças.

| Modelo | Oficial | Modelo 3D | Peças |
|---|---|---|---|
| Logitech G PRO X SUPERLIGHT 2 | 125,0 × 63,5 × 40,0 mm | 125,1 × 62,9 × 39,9 mm | 36 |
| Logitech G PRO X SUPERLIGHT | 125,0 × 63,5 × 40,0 mm | 125,1 × 62,9 × 39,9 mm | 37 |
| Delux M800 Pro | 124 × 64 × 38 mm | 124,1 × 63,2 × 38,0 mm | 35 |
| Delux M900 Pro (PRO+, 8K e Ultra) | 126,6 × 69 × 41,8 mm | 126,4 × 69,2 × 41,8 mm | 35 |
| VXE Dragonfly R1 (toda a linha) | ~120,6 × 64 × 37,8 mm (lojas) | 120,1 × 63,7 × 37,9 mm | 32 |
| HyperX Alloy Origins 60 | 296,0 × 105,5 × 36,9 mm | 296,0 × 105,6 × 37,2 mm | 233 |
| Akko/MonsGeek FUN60 Pro e Max | não publicada | 293,5 × 104,2 × 37,0 mm | 195 |
| Redragon Kumara K552 | 354 × 123 × 37 mm (lojas) | 354,0 × 123 × 37,9 mm + cabo | 317 |
| Redragon Fizz K617 | 296 × 106 × 34 mm (lojas) | 296,0 × 106,9 × 35,6 mm | 226 |
| HyperX Alloy Origins Core | 360,0 × 132,5 × 34,5 mm | 360,0 × 132,6 × 34,2 mm | 295 |

Limites conhecidos: a posição do conector dentro da entrada micro-USB do Superlight 1 é estimada; a frente do fundo do M900 Pro (pés, sensor e chaves) é estimada, porque a foto oficial só mostra a metade de trás; o fundo do R1, dos dois Alloy Origins, do FUN60 e do K617 é estimado, porque não há foto oficial dele;
as legendas usam fontes parecidas, não as originais; nenhuma foto de fabricante é guardada aqui; textos regulatórios da
etiqueta de baixo (CE, FCC…) não foram reproduzidos; a seção transversal entre as vistas é
deduzida das linhas visíveis em duas fotos ao mesmo tempo, não medida no aparelho real.
Marcas e símbolos pertencem aos donos e ficam em peças separadas (`marca*`), fáceis de ocultar.
