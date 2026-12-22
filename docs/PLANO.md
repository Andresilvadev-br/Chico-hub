# CHICO HUB — plano técnico de execução

## Princípios que decidem os empates

1. **Nada é exibido sem origem.** Todo valor na interface vem do Windows, do próprio dispositivo ou do catálogo assinado. Sem fonte, a interface diz "indisponível".
2. **Nenhum byte vai para um dispositivo desconhecido.** Comandos HID só são enviados quando VID/PID/usage page casam com uma entrada de catálogo ou com um protocolo autodescritivo (HID++, VIA).
3. **Suporte ≠ validação.** "Implementado a partir de protocolo público" e "validado em hardware físico" são estados distintos, e só o segundo dá o selo verde.
4. **Repouso custa zero.** Detecção por notificação do sistema, leituras com intervalo controlado e WebView destruída quando o app vai para a bandeja.

## Arquitetura

```
apps/desktop          Tauri 2 + Svelte 5 (interface, bandeja, notificações)
  └─ crates/chico-engine     serviços + despachante JSON de comandos + barramento de eventos
       ├─ chico-core         modelos, validação, SQLite, catálogo, assinaturas, bateria, perfis
       ├─ chico-protocols    HidIo + HID++, Razer, Compx/VXE, Attack Shark, HyperX, VIA, declarativo
       ├─ chico-platform     Windows: SetupAPI/CfgMgr, drivers, software, WUA, EDID, DDC/CI, Raw Input
       ├─ chico-audio        DSP puro + Core Audio/WASAPI + ponte Equalizer APO
       └─ chico-rgb          motor de efeitos + cliente OpenRGB SDK
tools/chico-cli       sondagem e auditoria em linha de comando, geração de chaves e assinatura
tools/devserver       MESMO motor sobre HTTP com dispositivos simulados (nunca empacotado)
catalog/              fabricantes, dispositivos e softwares oficiais (JSON)
vendor/ultra-motion-x SDK web compilado do repositório Ultra Motion X
```

Novos modelos entram por *pacotes de dispositivo* (JSON): reaproveitam um protocolo embutido ou
descrevem um protocolo simples com modelos de relatório validados. Nada é recompilado.

## Etapas

| # | Etapa | Critério de saída |
|---|---|---|
| 1 | Núcleo: modelos, validação, SQLite, catálogo, assinatura Ed25519 | testes unitários |
| 2 | Detecção real: SetupAPI + HID, agrupamento por ContainerId, hotplug | testes com árvores de dispositivos gravadas + execução em Windows real (CI) |
| 3 | Protocolos com transporte simulado byte a byte | testes de quadro, checksum, limites e falhas |
| 4 | Áudio: DSP, mixer, espectro, cadeia de microfone | testes numéricos (resposta em frequência, teto do limitador) |
| 5 | Drivers: inventário, catálogo oficial, download retomável, Authenticode, fila | testes com servidor local interrompendo a transferência |
| 6 | Bateria, perfis por jogo, RGB | testes de regressão, prioridade e restauração |
| 7 | Interface Svelte + Ultra Motion X ligada ao despachante | cada controle executa um comando real |
| 8 | Empacotamento NSIS, CI Windows, medição de desempenho | instalador gerado e executado em Windows |
| 9 | Auditoria visual em 8 resoluções × 5 escalas e relatórios | matriz automatizada sem estouro |

## Riscos assumidos e resposta

| Risco | Resposta |
|---|---|
| Não há hardware físico neste ambiente | Simuladores byte a byte nos testes; matriz física separada e em aberto em `docs/VALIDACAO_FISICA.md` |
| Processamento global de áudio exige APO assinado | Integração com Equalizer APO (interface de configuração documentada); a cadeia própria atua no microfone em tempo real |
| Delux não publica protocolo | Reconhecimento, diagnóstico e software oficial; nenhum controle nativo é declarado |
| Troca de dispositivo de áudio padrão não tem API pública | Usa `IPolicyConfig` (não documentada, usada por utilitários consolidados) e marca como experimental |
