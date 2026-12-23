# Launcher do Larp Pascal

Fonte em C# do `Larp Pascal.exe`, adaptado do launcher do [Larp-Navi v17.0](https://github.com/kazin1898/Larp-Navi/tree/v17.0) (kazin1898, GPL-3.0-or-later).

| Arquivo | O que é |
|---|---|
| `LarpPascal.cs` | A janela (teclado, mouse e controle XInput). |
| `LarpPascalCore.cs` | As linhas do `user.env`, a troca do `settings.ini`, a escolha da pasta do jogo e a chamada do `bin\launch.ps1`. |
| `launch-medir.ps1` | O **Modo medição**: grava onde o processador gasta tempo em `logs\medida-<data>\`. |
| `build.cmd` | Compila `..\Larp Pascal.exe` com o `csc.exe` do .NET Framework 4 que vem no Windows. |

Diferenças para o Larp-Navi: ajustes exclusivos de AMD desligados, `LARP_HOST_FLOAT=27`, XeSS-FG só em 2x, tema verde e sem atualizador automático.
