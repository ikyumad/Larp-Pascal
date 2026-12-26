# Larp Pascal

🌐 **Português (BR)** | [English](README.en.md)

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Base: Larp-Navi v16.9.1](https://img.shields.io/badge/base-Larp--Navi%20v16.9.1-informational)](https://github.com/kazin1898/Larp-Navi/tree/v16.9.1)
[![Target: NVIDIA Pascal (GTX 10)](https://img.shields.io/badge/target-NVIDIA%20Pascal%20(GTX%2010)-76B900)](CREDITS.md)

> [!NOTE]
> **Encontrou algum problema? A sua ajuda é essencial.** Se você baixou o Larp Pascal e algo deu errado (não abre, fecha sozinho, imagem com defeito, travamentos), [abra uma **New issue**](https://github.com/ikyumad/Larp-Pascal/issues/new) contando o que aconteceu e anexe o seu **`play.log`**. É com ele que analisamos a causa do erro para corrigir e atualizar o projeto.
>
> O arquivo fica em `logs\play.log`, dentro da pasta do Larp Pascal. **Pegue-o antes de abrir o jogo de novo:** ele é reescrito a cada abertura. O log pode mostrar o seu nome de usuário do Windows no caminho da pasta; troque antes de enviar, se preferir.

**Larp Pascal** é um fork do [Larp-Navi](https://github.com/kazin1898/Larp-Navi) ajustado para placas NVIDIA Pascal (série GTX 10), que não têm Mesh Shaders nem ray tracing em hardware. O Larp-Navi, por sua vez, vem do [LarpCity](https://github.com/larpcity/larp) com o **larp-nomesh-patch**.

O pacote não contém o jogo. Você precisa da sua própria cópia legal. O projeto não tem vínculo com a desenvolvedora nem com a distribuidora do jogo.

---

## Tenho uma GTX série 10. Funciona na minha?

Até agora, só a **GTX 1060 6 GB** foi testada. Se você tem outra placa da série, pode baixar e testar à vontade: o seu teste ajuda o projeto.

| Placa | Memória | O que esperar |
|---|---|---|
| GTX 1050 | 2 ou 3 GB | **Sem garantia.** Pode ser que nem o launcher nem o jogo abram. |
| GTX 1050 Ti | 4 GB | **Sem garantia.** Pode ser que nem o launcher nem o jogo abram. |
| GTX 1060 6 GB | 6 GB | **Testada.** É a placa usada no desenvolvimento. Veja o [desempenho medido](#desempenho-medido). |
| GTX 1070 / 1070 Ti / 1080 | 8 GB | **Não testadas.** Talvez rodem melhor que a 1060. |
| GTX 1080 Ti | 11 GB | **Não testada.** Talvez rode melhor que a 1060. |

- **1050 e 1050 Ti:** o maior risco é a memória de vídeo. Na 1060, o jogo passa de 5,5 GB, bem mais do que essas placas têm. Se quiser tentar, comece com 720p, XeSS Ultra Performance e geração de quadros desligada.
- **1070, 1070 Ti, 1080 e 1080 Ti:** elas são mais fortes e têm mais memória, então o desempenho pode ser melhor que o da 1060. Ainda não temos medição. O processador também pode limitar o ganho.

**Testou?** Abra uma [issue](https://github.com/ikyumad/Larp-Pascal/issues) mesmo que não tenha funcionado. Conte a placa, o processador, a RAM, as opções escolhidas no launcher e o FPS com a geração de quadros desligada. Se puder, anexe o `logs\play.log`. Ele mostra o caminho da sua pasta, que pode ter o seu nome de usuário do Windows: troque antes de enviar, se preferir.

---

## Versão atual: v1.1

[**Baixar Larp-Pascal-v1.1-GTX10.zip**](https://github.com/ikyumad/Larp-Pascal/releases/download/v1.1/Larp-Pascal-v1.1-GTX10.zip) · [Notas e SHA256SUMS.txt](https://github.com/ikyumad/Larp-Pascal/releases/tag/v1.1) · [Instalação](#instalação) · [Compilação](BUILD.md) · [Todas as versões](https://github.com/ikyumad/Larp-Pascal/releases)

Corrige a luz dentro de casas e lojas. Conferida no jogo, numa GTX 1060 6 GB. A v1.0 continua disponível.

### O que mudou na v1.1

**Imagem**

- **Fim da luz estourada em portas e janelas dentro de casas e lojas.** A luz indireta do quarto se apagava aos poucos e a exposição automática do jogo subia sem parar para compensar. Agora o interior guarda uma parte da luz de fora (`LARP_AMBIENT_ROOM`). Na mesma casa, a exposição ficou estável, em vez de subir milhares de vezes diante de um canto escuro.
- **Fim do aspecto de neon em portas e camas perto da entrada de luz.** O céu iluminava esses objetos como se não houvesse parede; dentro de casa essa luz agora tem limite (`LARP_AMBIENT_INSIDE`).
- Conferido no jogo de dia, numa casa e numa loja, e de noite, em casa e na rua, sem a volta do serrilhado noturno.

**Estabilidade**

- **Proteção contra uma queda rara** (`0x80004005`, "list did not close"). Se a placa recusar uma lista de comandos, o Larp envia uma vazia no lugar e o jogo continua. A causa é desconhecida, e a queda não se repetiu desde então.

**Processador**

- **Envio dos quadros à placa: de 12,7 para 3,0 ms**, com as cópias numa thread própria.
- **Releituras repetidas de texturas: de cerca de 40 mil para 10 mil por quadro.**
- **Isso ainda não aumentou o FPS de forma mensurável.** O limite hoje está em outras partes: a gravação dos desenhos e a própria placa.

<details>
<summary>v1.0 — luz noturna estável, menos memória de vídeo e quadros mais rápidos</summary>

**Imagem**

- **Fim das manchas de luz serrilhadas à noite.** Sem ray tracing, a luz indireta era estimada pelo que aparecia na tela, então saltava quando a câmera girava. Agora é uma média lenta e estável (`LARP_AMBIENT_STEADY`). Confirmado na rua e dentro de lojas.

**Memória de vídeo**

- **Reserva da geometria: de 321 para 171 MB.** Os objetos dividem dois blocos contínuos, em vez de ocupar uma fatia fixa de 4 MB cada. Uma proteção diminui os lotes se um bloco encher.
- **Cópias de memória: de cerca de 750 para 630 MB**, sem os blocos compartilhados, que só desperdiçavam memória nesta placa.
- **O Alt+Tab não deixa mais o jogo preso em 1 a 3 FPS.** A geometria agora tem prioridade alta na memória de vídeo: o FPS cai e volta.

**Desempenho**

- **De 3 a 10% menos tempo por quadro que o código da v1.0-beta1**, na mesma rua, com a mesma resolução e o mesmo upscaler ([tabela](#desempenho-medido)).
- Triângulos invisíveis saem antes do desenho, cerca de metade das listas de comandos por quadro, novo otimizador de shaders e menos espera entre threads do processador.
- **Detalhe dos objetos conforme a resolução interna.** O jogo escolhe o detalhe para 1080p, mas o upscaler renderiza menos. No nosso teste ficou de 1 a 7% mais rápido, sem diferença percebida na imagem. Vem ligado; dá para desligar em *Avançado*.

**Launcher**

- Botão de idioma claro (Português / English), com a escolha salva na hora.

</details>

<details>
<summary>v1.0-beta1 — primeira versão para GTX 10</summary>

- **Personagens sem buracos pretos:** o caminho lento da geometria gravava a posição sem a marca de conta exata, e os passes de cor e de profundidade discordavam. Agora os dois batem. Confirmado no jogo nas 3 câmeras.
- **Ajustes exclusivos de AMD desligados** (`LARP_NATIVE_F16`, `LARP_F16_HW_CVT`, `LARP_RDNA_FLOAT`, `LARP_MESH_FAST_AMD`): eram a causa da tela com cores estouradas na GTX 1060. Os shaders do LumeGX-RDNA1 (`LARP_LUMEGX_REPLACE`) também vêm desligados: a placa recusa um deles.
- **Leitura única por desenho (`LARP_SHIFTS_TABLE`):** o motor relia em cada pixel uma tabela que é igual para a tela toda. No teste sintético, essa sequência caiu de 2,04 para 0,16 ms, com os mesmos valores lidos.
- **Multiplicação do console mais barata (`LARP_HOST_FLOAT=27`).** Sozinha não mostrou ganho comprovado de FPS.
- **Partes do Larp-Navi v17.0:** `LARP_MESH_SPLIT_POOL`, `LARP_COALESCE_LAYER_LISTS`, `LARP_INFLATE_CACHE_MB`, `LARP_DSP_ASYNC` e o ajuste de pouca RAM do `mimalloc`.
- **Launcher próprio (`Larp Pascal.exe`)**

</details>

---

## Desempenho (medido)

GTX 1060 6 GB (driver 582.78), Ryzen 5 3600, 16 GB de RAM, Windows 11. Preset Xbox Series S nativo, saída 1080p, XeSS Qualidade (render interno 1280×720). "Reais" são os quadros renderizados, sem contar os gerados.

| Comparação | Antes | Depois |
|---|---|---|
| Parado em casa, ~8.460 desenhos, XeSS-FG 2x (v16.9.1 com a correção dos buracos → com as partes da v17) | 8,81 FPS reais (113,3 ms) | **9,60 FPS reais (104,0 ms)** |
| 6.500 desenhos rápidos, XeSS-FG 2x → geração de quadros desligada | 9,66 FPS reais | **11,39 FPS reais** |

As cenas são livres, não um benchmark fixo.

**v1.0-beta1 → v1.0**, mesma rua à noite, geração de quadros desligada:

| Mesma rua à noite, 1080p, XeSS Qualidade, geração de quadros desligada | Código da v1.0-beta1 | v1.0 |
|---|---|---|
| 4.500 a 6.000 desenhos por quadro | 74,0 ms (13,5 FPS) | **70,7 ms (14,1 FPS)** |
| 6.000 a 7.500 desenhos por quadro | 80,1 ms (12,5 FPS) | **72,4 ms (13,8 FPS)** |

**Com XeSS-FG 2x** (1080p, XeSS Qualidade, detalhe conforme a resolução):

| Cena | FPS reais | FPS na tela |
|---|---|---|
| Parado na rua | cerca de 15 | **30** |
| Dirigindo pela cidade | cerca de 13 | **26** |

"Na tela" conta os quadros gerados. O jogo continua respondendo no ritmo dos reais.

### Limites atuais

- **30 FPS nativos são a meta, não o estado atual.** Espere cerca de 13 a 16 FPS reais numa GTX 1060 6 GB em 1080p com XeSS Qualidade. A placa e o processador (Ryzen 5 3600) limitam quase por igual.
- **Estas placas não têm ray tracing.** A luz indireta é um substituto: mais uniforme que a do console, e leva até uns 20 segundos para se ajustar ao entrar num lugar bem mais claro ou mais escuro. Perto de janelas, um leve tom azulado pode sobrar.
- O jogo ocupa quase toda a memória de vídeo de uma placa de 6 GB, e 16 GB de RAM ficam perto do limite.
- Em alta velocidade, por ruas onde você ainda não passou, o asfalto pode ficar borrado por alguns segundos até a textura carregar.
- O MVFG deixa rastro atrás do carro e do personagem em velocidade.
- Um travamento da placa (`0x887A0006`) aconteceu uma vez no desenvolvimento, com o código da v1.0-beta1. Não foi reproduzido e a causa é desconhecida.
- As outras placas da série GTX 10 não foram testadas.

---

## Instalação

Requisitos: Windows 10/11 x64, processador com AVX2 (x86-64-v3), NVIDIA GTX série 10, 16 GB de RAM, [Visual C++ Redistributable 2015–2022 x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) e uma cópia legal do jogo.

1. Baixe o ZIP em [Releases](https://github.com/ikyumad/Larp-Pascal/releases). Os arquivos "Source code" do GitHub não são o pacote para jogar.
2. Confira o SHA-256 no PowerShell e compare com o `SHA256SUMS.txt` da release:
   ```powershell
   Get-FileHash .\Larp-Pascal-v1.1-GTX10.zip -Algorithm SHA256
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
