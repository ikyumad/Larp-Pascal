# Larp Pascal

🌐 **Português (BR)** | [English](README.en.md)

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Base: Larp-Navi v16.9.1](https://img.shields.io/badge/base-Larp--Navi%20v16.9.1-informational)](https://github.com/kazin1898/Larp-Navi/tree/v16.9.1)
[![Target: NVIDIA Pascal (GTX 10)](https://img.shields.io/badge/target-NVIDIA%20Pascal%20(GTX%2010)-76B900)](CREDITS.md)

> [!NOTE]
> **Encontrou algum problema? A sua ajuda é essencial.** Se você baixou o Larp Pascal e algo deu errado (não abre, fecha sozinho, imagem com defeito, travamentos), [abra uma **New issue**](https://github.com/ikyumad/Larp-Pascal/issues/new) contando o que aconteceu e anexe o seu **`play.log`**. É com ele que analisamos a causa do erro para corrigir e atualizar o projeto.
>
> O arquivo fica em `logs\play.log`, dentro da pasta do Larp Pascal. **Pegue-o antes de abrir o jogo de novo:** ele é reescrito a cada abertura. O log pode mostrar o seu nome de usuário do Windows no caminho da pasta; troque antes de enviar, se preferir.


> [!IMPORTANT]
> **O processador é o gargalo, junto com a placa de vídeo.** No PC usado para desenvolver o Larp Pascal, o processador (Ryzen 5 3600) chega a 100% durante o jogo, e a placa de vídeo (GTX 1060 6 GB) também. É por isso que o FPS ainda é baixo.
>
> **Você tem uma máquina melhor (placa de vídeo e processador mais fortes)?** Baixe, teste e conte como foi numa [issue do GitHub](https://github.com/ikyumad/Larp-Pascal/issues): placa, processador, RAM, opções do launcher e FPS. Ainda não temos medição em máquinas melhores, e o seu teste ajuda o projeto a saber quanto dá para ganhar.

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
- **1070, 1070 Ti, 1080 e 1080 Ti:** elas são mais fortes e têm mais memória, então o desempenho pode ser melhor que o da 1060. Ainda não temos medição. No PC de desenvolvimento, o processador (Ryzen 5 3600) chega a 100% e também é um gargalo; numa máquina com placa e processador melhores, o ganho pode ser maior. Se você tem uma máquina assim, teste e conte numa issue.

**Testou?** Abra uma [issue](https://github.com/ikyumad/Larp-Pascal/issues) mesmo que não tenha funcionado. Conte a placa, o processador, a RAM, as opções escolhidas no launcher e o FPS com a geração de quadros desligada. Se puder, anexe o `logs\play.log`. Ele mostra o caminho da sua pasta, que pode ter o seu nome de usuário do Windows: troque antes de enviar, se preferir.

---

## Versão atual: v1.2

[**Baixar Larp-Pascal-v1.2-GTX10.zip**](https://github.com/ikyumad/Larp-Pascal/releases/download/v1.2/Larp-Pascal-v1.2-GTX10.zip) · [Notas e SHA256SUMS.txt](https://github.com/ikyumad/Larp-Pascal/releases/tag/v1.2) · [Instalação](#instalação) · [Compilação](BUILD.md) · [Todas as versões](https://github.com/ikyumad/Larp-Pascal/releases)

Corrige a queda "list did not close" (que a v1.1 não tinha corrigido), traz o painel completo no F9, o launcher com 4 presets e o botão ↻ Atualizar, e mostra a memória de vídeo detalhada no painel. Conferida no jogo, numa GTX 1060 6 GB. A v1.1 continua disponível.

### O que mudou na v1.2

**Estabilidade**

- **Fim da queda "list did not close" (`0x80004005`).** A v1.1 só tinha uma proteção que descartava o quadro e continuava; agora a causa (uma corrida ao perguntar duas vezes pelo pipeline de malha) foi corrigida. É a correção para o crash de interior/streaming da [issue #1](https://github.com/ikyumad/Larp-Pascal/issues/1).
- **Menos descargas de malha por quadro:** os lotes de malha continuam abertos sobre barreiras que não gravam nada.

**Desempenho e processador**

- **Cerca de 800 execuções de programas de ray tracing por quadro deixam de ser feitas** (elas não fazem nada nas placas sem ray tracing) e as tarefas de gravação ganham prioridade. Medido em 720p Ultra Performance: 58,1 → 48,0 ms por quadro (17,2 → 20,8 FPS).
- **Fim da trava de 14 FPS:** o envio do quadro à placa não espera mais o vsync (`LARP_NO_TEARING=1`), que deixava o `Present` preso em cerca de 71 ms.
- **Tradutor mais rápido** (`LARP_FAST_BUF_ADDR=1`, `LARP_SHADER_D2=1`) e flush de denormais (`LARP_DENORMALS=flush`), agora nos 4 presets do launcher.
- **Teto do passo de simulação** (`LARP_SIM_STEP_CAP_MS=150`): abaixo de 15 FPS o jogo não fica mais em câmera lenta.
- **Na GTX 1060, o FPS continua limitado pelo processador e pela placa**, os dois em 100% (veja [Limites atuais](#limites-atuais)).

**Imagem**

- **Novos substitutos de shaders para a luz indireta** (do LarpCity: FinalGather, ScreenProbes e máscaras de material) e **composite estruturado do `6318f669` (PS_CompositeNMB)** com os deslocamentos corrigidos — a tela vermelha era um erro nesses deslocamentos.
- **Shaders do LumeGX removidos** do pacote (na v1.1 já ficavam desligados por padrão).

**Painel do F9**

- **Telemetria completa:** processador e placa de vídeo, FPS real e FPS com FG em verde ao lado, tempo de quadro, gráfico, médio/mín/máx da sessão, 1% low e 0,1% low, uso de CPU/RAM/VRAM/GPU do PC × do jogo, VRAM por pool e sistema.
- **F9 em 3 estados:** Off → Básico → Completo → Off.
- **VRAM com nome:** pools de heaps de descritores, swap chain e PSOs, linhas dos SDKs (XeSS, XeSS-FG, FSR-FG, MVFG) e a linha "não nomeada por nenhum pool" só com o resto.

**Launcher v1.2**

- **4 presets:** Performance, Leve, Series S Nativo e Series X Nativo, todos com as chaves testadas em 29/12.
- **Botão ↻ Atualizar:** baixa a última release do GitHub, confere o SHA-256 e preserva `user.env`, `user.ps1`, `settings.ini`, saves, cache e logs.
- **XeSS-FG pelo caminho testado** (`LARP_XESS_FG=2` com `LARP_FRAME_GENERATION=off`).

<details>
<summary>v1.1 — luz estável dentro de casas e lojas, proteção contra uma queda rara</summary>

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

</details>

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
- **Ajustes exclusivos de AMD desligados** (`LARP_NATIVE_F16`, `LARP_F16_HW_CVT`, `LARP_RDNA_FLOAT`, `LARP_MESH_FAST_AMD`): eram a causa da tela com cores estouradas na GTX 1060.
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

**v1.2, medido em 29/12** (preset Xbox Series S Nativo, 1080p, XeSS-FG 2x):

| Teste | FPS reais | FPS na tela | Placa | Memória de vídeo |
|---|---|---|---|---|
| XeSS Qualidade (1280×720 interno), 15 min | 12,6 a 13,8 | cerca de 25 | 97 a 100% | 5,2 a 5,36 GB de um orçamento de 5,0 a 5,2 GB |
| XeSS Balanceado (58% interno), 20 min pelo launcher v1.2 | 12,6 a 15,0 no mundo (mediana ~14) | cerca de 26 a 30 | cerca de 100% | 5,1 a 5,2 GB de um orçamento de 4,9 a 5,1 GB |

**v1.1 → v1.2, 720p Ultra Performance** (Rodada 30, mesma rua, desenhos parecidos): 58,1 → 48,0 ms por quadro (17,2 → 20,8 FPS).

**A memória de vídeo não sobra:** numa placa de 6 GB o jogo usa quase todo o orçamento — na última sessão, cerca de 5,1 a 5,2 GB de uso contra um orçamento de 4,9 a 5,1 GB (acima do orçamento em vários momentos) — e ainda cerca de 1,1 GB da memória compartilhada com a placa, que sai da RAM do PC. O XeSS e o XeSS-FG usam cerca de 400 a 490 MB dentro dos SDKs da Intel, que o port não controla; desligar a geração de quadros libera cerca de 200 MB. O painel do F9 mostra a VRAM por pool, incluindo essas linhas dos SDKs.

### Limites atuais

- **30 FPS nativos são a meta, não o estado atual.** Espere cerca de 13 a 16 FPS reais numa GTX 1060 6 GB em 1080p com XeSS Qualidade. Com XeSS Balanceado, a medição de 29/12 ficou em 12,6 a 15,0 FPS reais no mundo (mediana ~14; cerca de 26 a 30 na tela com XeSS-FG 2x): o gargalo está no processador e na placa, não só na resolução interna.
- **O processador é o gargalo, junto com a placa de vídeo.** No PC de desenvolvimento, o processador (Ryzen 5 3600) chega a 100% durante o jogo, e a placa (GTX 1060 6 GB) também. Por isso, uma máquina melhor (placa de vídeo e processador mais fortes) pode rodar melhor — ainda não temos medição. Se você tem uma máquina assim, teste e conte numa [issue](https://github.com/ikyumad/Larp-Pascal/issues).
- **Estas placas não têm ray tracing.** A luz indireta é um substituto: mais uniforme que a do console, e leva até uns 20 segundos para se ajustar ao entrar num lugar bem mais claro ou mais escuro. Perto de janelas, um leve tom azulado pode sobrar.
- **Falta memória de vídeo:** o jogo ocupa quase toda a placa de 6 GB — na última sessão, cerca de 5,1 a 5,2 GB de uso contra um orçamento de 4,9 a 5,1 GB (acima do orçamento em vários momentos), com cerca de 1,1 GB na memória compartilhada — e 16 GB de RAM ficam perto do limite. Quando a placa passa do orçamento, o port reduz o detalhe das texturas distantes (até 2 de 4 níveis) e, em certas partes, a rua fica borrada por alguns segundos até a memória liberar; isso continua em otimização. Desligar a geração de quadros XeSS-FG libera cerca de 200 MB.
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
   Get-FileHash .\Larp-Pascal-v1.2-GTX10.zip -Algorithm SHA256
   ```
3. Botão direito no ZIP → *Propriedades* → *Desbloquear*. Extraia numa pasta nova, fora de *Arquivos de Programas*.
4. Abra **`Larp Pascal.exe`**, indique a pasta com `game_scarlett_master.exe` e clique em **Jogar**.

**A primeira abertura é lenta:** a placa compila os shaders e isso pode levar 40 minutos ou mais. As próximas são rápidas.

Para conferir os arquivos já extraídos, abra **`Verificar arquivos.cmd`**. Ele acusa arquivo corrompido ou faltando. A garantia de origem é o SHA-256 do ZIP, comparado com o da release.

**Atualização:** extraia numa pasta nova e copie `data\` (seus saves) da pasta antiga antes da primeira partida. O launcher reescreve o `user.env` a cada partida. Ajustes seus vão no `user.ps1`, que nenhum launcher altera. Na v1.2, o botão **↻ Atualizar** do launcher baixa e instala a última release, conferindo o SHA-256 e preservando seus arquivos.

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
