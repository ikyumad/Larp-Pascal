# Launcher do Larp Pascal

Fonte em C# do `Larp Pascal.exe`, adaptado do launcher do [Larp-Navi v17.0](https://github.com/kazin1898/Larp-Navi/tree/v17.0) (kazin1898, GPL-3.0-or-later).

| Arquivo | O que é |
|---|---|
| `LarpPascal.cs` | A janela (teclado, mouse e controle XInput), o botão **Atualizar** e a comparação dos 4 presets. |
| `LarpPascalCore.cs` | As linhas do `user.env`, a troca do `settings.ini`, a escolha da pasta do jogo, a chamada do `bin\launch.ps1` e o atualizador via GitHub Releases (`ikyumad/Larp-Pascal`). |
| `launch-medir.ps1` | O **Modo medição**: grava onde o processador gasta tempo em `logs\medida-<data>\`. |
| `build.cmd` | Compila `..\Larp Pascal.exe` com o `csc.exe` do .NET Framework 4 que vem no Windows. |

Diferenças para o Larp-Navi: ajustes exclusivos de AMD desligados, `LARP_HOST_FLOAT=27`, XeSS-FG ligado por `LARP_XESS_FG` (só em 2x na GTX 1060), tema verde, 4 presets (Performance, Leve, Series S Nativo, Series X Nativo) e atualizador pelo botão **↻ Atualizar** (baixa a última release do GitHub, confere o SHA-256 e preserva `user.env`, `user.ps1`, `settings.ini`, `settings.mode`, `settings.rdna1.ini`, `Larp Pascal.ini`, `options.ini`, saves, cache e logs). Nos 4 presets entram as chaves do braço testado em 29/12: `LARP_NO_TEARING=1`, `LARP_DENORMALS=flush`, `LARP_SIM_STEP_CAP_MS=150`, `LARP_FAST_BUF_ADDR=1`, `LARP_SHADER_D2=1`. Versão v1.2.

Testes sem abrir o jogo: `--dry-run <env> <data> --choices "2/xess:quality/0@1920x1080" --sem-mouse`, `--test-updater` e `--check-update`.
