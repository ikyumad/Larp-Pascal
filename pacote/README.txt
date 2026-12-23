LARP PASCAL {{VERSAO}} (GTX 10 series) - README
================================================

Larp Pascal is a version of Larp-Navi (kazin1898) tuned for NVIDIA Pascal cards. It
runs the Xbox Series copy of the game that YOU provide. NO GAME FILES ARE INCLUDED.

REQUIREMENTS: Windows 10/11 x64, an AVX2 CPU, an NVIDIA GTX 10 card (only a GTX 1060
6 GB was tested), 16 GB of RAM and the Visual C++ Redistributable 2015-2022 x64:
https://aka.ms/vs/17/release/vc_redist.x64.exe

HOW TO PLAY
1. Right-click the zip -> Properties -> Unblock. Extract it into a new folder.
2. Open "Larp Pascal.exe" and choose the folder with game_scarlett_master.exe.
3. Pick your options and press PLAY. The first launch compiles shaders and can take
   40 minutes or more.

CHECK THE FILES: compare Get-FileHash .\{{ZIP}} -Algorithm SHA256
with SHA256SUMS.txt on GitHub. "Verificar arquivos.cmd" checks the extracted folder.

TROUBLESHOOTING: create user.ps1 in this folder, one line per switch.
- Odd light or colors:      $env:LARP_HOST_FLOAT = '11'
- Black screen or freeze:   $env:LARP_SHIFTS_TABLE = '0'
- Broken geometry:          $env:LARP_MESH_SPLIT_POOL = '0'

Saves are in data\. To update, extract into a new folder and copy only data\.
License: GPL-3.0-or-later. Credits: CREDITS.txt. Third parties: THIRD-PARTY-NOTICES.txt.
Source: https://github.com/ikyumad/Larp-Pascal/tree/{{VERSAO}}
