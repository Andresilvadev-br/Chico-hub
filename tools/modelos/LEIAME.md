# Modelos 3D procedurais

Mouses modelados por código no Blender (`bpy`, só CPU), peça por peça, a partir das
medidas oficiais e de medições feitas nas fotos dos fabricantes.

    python -m venv v && v/bin/pip install bpy numpy scipy shapely matplotlib
    v/bin/python superlight2.py saida frente34,topo,explodida branco 1400 24
    v/bin/python m800pro.py saida oficial_m800,tras34 preto 1400 24

- `nucleo.py` – superfície do corpo, recorte de peças (espessura, borda e folga), materiais, estúdio.
- `previas.py` – câmeras e vista explodida.
- Um arquivo por aparelho: só números medidos e a lista de peças.

| Modelo | Oficial | Modelo 3D | Peças |
|---|---|---|---|
| Logitech G PRO X SUPERLIGHT 2 | 125,0 × 63,5 × 40,0 mm | 125,1 × 62,9 × 39,9 mm | 36 |
| Delux M800 Pro | 124 × 64 × 38 mm | 124,1 × 63,2 × 38,0 mm | 35 |

Limites conhecidos: nenhuma foto de fabricante é guardada aqui; textos regulatórios da
etiqueta de baixo (CE, FCC…) não foram reproduzidos; a seção transversal entre as vistas é
deduzida das linhas visíveis em duas fotos ao mesmo tempo, não medida no aparelho real.
Marcas e símbolos pertencem aos donos e ficam em peças separadas (`marca*`), fáceis de ocultar.
