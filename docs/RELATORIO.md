# CHICO HUB 0.2.0 — relatório de entrega

Tudo aqui foi executado; o que não pôde ser está dito. **Nenhum ajuste foi conferido em aparelho físico.**

## Resultado dos testes

| Verificação | Onde | Resultado |
|---|---|---|
| Testes do núcleo em Rust | Linux e Windows (Actions) | 73 aprovados |
| Clippy sem avisos | Linux e Windows | aprovado |
| Tipos da interface (svelte-check) | Linux | 0 erros |
| Instaladores NSIS (5,1 MB) e MSI (6,4 MB) | Windows real (Actions) | gerados, instalados e removidos sem sobras |
| Janela real a 100, 125, 150, 175 e 200% | Windows real | 9 telas em cada escala, sem erro |
| Atualização de uma versão para outra | Windows real | aprovada, ajustes mantidos |
| Parado na bandeja | Windows real | 25 MB e 0% de um núcleo em 20 s |
| 8 resoluções × 5 escalas | navegador, dados de amostra | 1.120 telas; os defeitos achados foram corrigidos e as telas afetadas, repetidas |
| Uso pesado | navegador, sem placa de vídeo | 35 sequências em 26 s; elementos na memória 2.558 → 2.558 |

A fluidez **não foi medida em placa de vídeo real**: o ambiente de teste não tem uma. O aplicativo acompanha a taxa do monitor e não tem limite próprio de quadros.

## Funções

| Função | Situação |
|---|---|
| Detecção em tempo real de aparelhos USB, HID e monitores | Implementada e testada |
| Drivers instalados, assinatura digital e programas do fabricante | Implementada e testada |
| Download oficial com retomada, conferência de editor e instalação | Implementada e testada (servidor local) |
| Atualização por dentro do aplicativo | Implementada e testada; falta a chave no GitHub para publicar |
| Instalador, bandeja, início com o Windows e desinstalação | Implementada e testada |
| Perfis, troca por programa, cópia de segurança | Implementada e testada |
| Bateria: leitura, histórico e avisos | Implementada e aguardando hardware físico |
| DPI, taxa de resposta e energia: Logitech, Razer, VXE, Attack Shark, HyperX | Implementada e aguardando hardware físico |
| Headsets HyperX: microfone, retorno, equalizador pronto, desligamento | Implementada e aguardando hardware físico |
| Teclados VIA: brilho, velocidade e cor | Implementada e aguardando hardware físico |
| Monitor: resolução, taxa, orientação, HDR, tela principal, brilho, contraste, entrada e cor | Implementada e aguardando hardware físico |
| Áudio: volume por programa, rotas, espectro e picos | Implementada e aguardando hardware físico (o Windows de teste não tem placa de som) |
| Diagnóstico de mouse, teclado, controle e som | Implementada e aguardando hardware físico |
| Fotos oficiais | Parcialmente implementada: 367 endereços de foto oficial; modelos sem foto mostram um desenho do tipo |
| Remapear teclas, macros, efeitos gravados e Rapid Trigger | Ainda pendente |
| Equalizador para qualquer fone e tratamento de microfone | Ainda pendente (exige driver de áudio assinado) |
| OpenRGB | Ainda pendente |
| Delux M900 Pro e M900 Pro 8K | DPI, taxa, sensor, debounce e repouso; pacotes iguais aos do programa oficial, ainda não testados num mouse real |

**Modelos:** 222 no catálogo, 131 com ajustes por protocolo público e 91 apenas reconhecidos.

## Movimento

| Motor | Papel |
|---|---|
| GSAP | telas, peças, linhas do tempo e SVG |
| Ultra Motion X | molas que seguem o cursor, partículas da abertura e medição que ajusta a qualidade |
| Three.js | teclado iluminado e luz sobre as fotos, carregado só quando a tela pede |
| CSS | cores, bordas e o toque dos botões |

Os três primeiros dividem um único laço, que para quando nada se move.
Plugins em uso: Flip, SplitText, DrawSVG, MorphSVG, MotionPath, CustomEase, CustomWiggle, Draggable e Inertia.
Fora de uso: Physics2D, Observer e CustomBounce, sem função aqui; Rive, por não haver arquivo `.riv` próprio ou licenciado — o lugar dele é ocupado por SVG com GSAP.

| Tela | Movimento |
|---|---|
| Abertura | a luz desenha o contorno do símbolo, as placas travam e o símbolo voa até o menu; qualquer tecla pula |
| Início | entrada em sequência, foto que inclina com o cursor, reorganização sem piscar, chegada e queda de aparelho |
| Aparelho | a foto voa do cartão até o palco e volta; arraste com inércia, luz que segue o cursor, linhas até os ajustes |
| Áudio | cabos que se desenham, brilho conforme o som real, espectro ao vivo |
| Iluminação | teclado em 3D com prévia do efeito, pressão das teclas |
| Bateria | histórico que se desenha e pulso quando a carga está crítica |
| Perfis e Drivers | listas que abrem empurrando o conteúdo, ícone que muda conforme a etapa |
| Diagnóstico e Configurações | marcador que desliza entre as opções |

## O que mudou da fase anterior

- Trocar de tela era um corte; agora a mesma foto continua de uma tela para a outra.
- Passar o cursor em um aparelho e sair podia travar o aplicativo. Corrigido.
- Visitar o Início várias vezes acumulava memória: 11 mil elementos em meio minuto. Agora fica em 2.558.
- Com o computador na bateria, um movimento pausado mantinha o processador acordado. Corrigido.
- Resolução e taxa do monitor mudam por aqui, com volta automática em 15 segundos.
- Só português do Brasil.

## Dependências externas

- As fotos não estão no repositório: o aplicativo baixa do site do fabricante para o computador do usuário. O direito de uso não foi confirmado.
- Sem certificado de assinatura de código, o Windows pode mostrar o aviso do SmartScreen na primeira instalação.
- A conferência com aparelhos reais está em [VALIDACAO_FISICA.md](VALIDACAO_FISICA.md).
