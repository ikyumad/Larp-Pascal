# Larp Pascal

🌐 **Português (BR)** | [English](README.en.md)

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Base: Larp-Navi v16.9.1](https://img.shields.io/badge/base-Larp--Navi%20v16.9.1-informational)](https://github.com/kazin1898/Larp-Navi/tree/v16.9.1)
[![Target: NVIDIA Pascal (GTX 10)](https://img.shields.io/badge/target-NVIDIA%20Pascal%20(GTX%2010)-76B900)](CREDITS.md)

**Larp Pascal** é um fork do [Larp-Navi](https://github.com/kazin1898/Larp-Navi) ajustado para placas NVIDIA Pascal (série GTX 10), que não têm Mesh Shaders nem ray tracing em hardware. O Larp-Navi, por sua vez, vem do [LarpCity](https://github.com/larpcity/larp) com o **larp-nomesh-patch**.

O pacote não contém o jogo. Você precisa da sua própria cópia legal. O projeto não tem vínculo com a desenvolvedora nem com a distribuidora do jogo.

---

## Versão atual: v1.0-beta1

[**Baixar Larp-Pascal-v1.0-beta1-GTX10.zip**](https://github.com/ikyumad/Larp-Pascal/releases/download/v1.0-beta1/Larp-Pascal-v1.0-beta1-GTX10.zip) · [Notas e SHA256SUMS.txt](https://github.com/ikyumad/Larp-Pascal/releases/tag/v1.0-beta1) · [Instalação](#instalação) · [Compilação](BUILD.md)

> **Beta:** a última otimização desta versão (`LARP_SHIFTS_TABLE`) passou nos testes automáticos e num teste sintético na GTX 1060, mas ainda não foi medida dentro do jogo.

### v1.0-beta1 — primeira versão para GTX 10

- **Personagens sem buracos pretos:** o caminho lento da geometria gravava a posição sem a marca de conta exata, e os passes de cor e de profundidade discordavam. Agora os dois batem. Confirmado no jogo nas 3 câmeras.
- **Ajustes exclusivos de AMD desligados** (`LARP_NATIVE_F16`, `LARP_F16_HW_CVT`, `LARP_RDNA_FLOAT`, `LARP_MESH_FAST_AMD`): eram a causa da tela com cores estouradas na GTX 1060. Os shaders do LumeGX-RDNA1 (`LARP_LUMEGX_REPLACE`) também vêm desligados: a placa recusa um deles.
- **Leitura única por desenho (`LARP_SHIFTS_TABLE`):** o motor relia em cada pixel uma tabela que é igual para a tela toda. No teste sintético, essa sequência caiu de 2,04 para 0,16 ms, com os mesmos valores lidos.
- **Multiplicação do console mais barata (`LARP_HOST_FLOAT=27`).** Sozinha não mostrou ganho comprovado de FPS.
- **Partes do Larp-Navi v17.0:** `LARP_MESH_SPLIT_POOL`, `LARP_COALESCE_LAYER_LISTS`, `LARP_INFLATE_CACHE_MB`, `LARP_DSP_ASYNC` e o ajuste de pouca RAM do `mimalloc`.
- **Launcher próprio (`Larp Pascal.exe`):** tema verde, português e inglês, resolução, upscaler, geração de quadros e Modo medição.

---

## Desempenho (medido)

GTX 1060 6 GB (driver 582.78), Ryzen 5 3600, 16 GB de RAM, Windows 11. Preset Xbox Series S nativo, saída 1080p, XeSS Qualidade (render interno 1280×720). "Reais" são os quadros renderizados, sem contar os gerados.

| Comparação | Antes | Depois |
|---|---|---|
| Parado em casa, ~8.460 desenhos, XeSS-FG 2x (v16.9.1 com a correção dos buracos → com as partes da v17) | 8,81 FPS reais (113,3 ms) | **9,60 FPS reais (104,0 ms)** |
| 6.500 desenhos rápidos, XeSS-FG 2x → geração de quadros desligada | 9,66 FPS reais | **11,39 FPS reais** |

As cenas são livres, não um benchmark fixo. A v1.0-beta1 ainda não tem medição própria no jogo.

### Limites conhecidos

- **30 FPS nativos ainda não são alcançados na GTX 1060.** É a meta do projeto, não o estado atual.
- Com tudo no mínimo e geração de quadros ligada, o gargalo passa a ser o processador.
- 16 GB de RAM ficam quase no limite. Feche navegador e programas pesados.
- O MVFG 2x deixa um rastro atrás do carro e do personagem em velocidade. Prefira XeSS-FG 2x ou desligado.
- Só testado numa GTX 1060 6 GB. As outras placas da série GTX 10 não foram testadas.

---

## Instalação

Requisitos: Windows 10/11 x64, processador com AVX2 (x86-64-v3), NVIDIA GTX série 10, 16 GB de RAM, [Visual C++ Redistributable 2015–2022 x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) e uma cópia legal do jogo.

1. Baixe o ZIP em [Releases](https://github.com/ikyumad/Larp-Pascal/releases). Os arquivos "Source code" do GitHub não são o pacote para jogar.
2. Confira o SHA-256 no PowerShell e compare com o `SHA256SUMS.txt` da release:
   ```powershell
   Get-FileHash .\Larp-Pascal-v1.0-beta1-GTX10.zip -Algorithm SHA256
   ```
3. Botão direito no ZIP → *Propriedades* → *Desbloquear*. Extraia numa pasta nova, fora de *Arquivos de Programas*.
4. Abra **`Larp Pascal.exe`**, indique a pasta com `game_scarlett_master.exe` e clique em **Jogar**.

**A primeira abertura é lenta:** a placa compila os shaders e isso pode levar 40 minutos ou mais. As próximas são rápidas.

Para conferir os arquivos já extraídos, abra **`Verificar arquivos.cmd`**. Ele acusa arquivo corrompido ou faltando. A garantia de origem é o SHA-256 do ZIP, comparado com o da release.

**Atualização:** extraia numa pasta nova e copie `data\` (seus saves) da pasta antiga antes da primeira partida. O launcher reescreve o `user.env` a cada partida. Ajustes seus vão no `user.ps1`, que nenhum launcher altera.

---

## Documentação

- [Variáveis e interruptores](docs/environment-variables.md)
- [Problemas e códigos de erro](docs/troubleshooting-and-crashes.md)
- [Controles, mouse e teclado](docs/controls-and-input.md)
- [Geração de quadros](docs/frame-generation.md)
- [Como as versões são lançadas](docs/releases.md)

Parte desses guias vem do LarpCity e do Larp-Navi e está em inglês.

## Créditos

O Larp Pascal só existe por causa do **[Larp-Navi](https://github.com/kazin1898/Larp-Navi)** (Caique V, kazin1898), do **[LarpCity](https://github.com/larpcity/larp)**, do **[larp-nomesh-patch](https://github.com/cgz12345/larp-nomesh-patch)** e dos outros projetos listados em **[CREDITS.md](CREDITS.md)**. O histórico completo de commits deles está preservado neste repositório.

## Licença

**GNU General Public License v3.0 ou posterior (`GPL-3.0-or-later`)**. Veja [LICENSE](LICENSE).
