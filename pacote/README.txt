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
- Broken geometry:          $env:LARP_MESH_ARENA = '0'

F9 shows the performance panel in 3 states (basic, full, off). The launcher's Update
button downloads and installs the latest GitHub release, checks its SHA-256 and keeps
your files.

Saves are in data\. To update, extract into a new folder and copy only data\.
LIMITS TODAY
- 30 native fps is not reached on the GTX 1060 yet. That is the project's goal. Expect
  about 13 to 16 real fps at 1080p with XeSS Quality. With XeSS Balanced, the 29/12
  measurement was 12.6 to 15.0 real fps in the world (about 26 to 30 on screen with
  XeSS-FG 2x).
- The CPU is a bottleneck, together with the graphics card: on the development PC,
  the Ryzen 5 3600 reaches 100% while the game runs, and so does the GTX 1060 6 GB.
  On a better machine (faster graphics card and CPU) performance may be better.
- Tested it on a better machine? Tell us how it went in a GitHub issue:
  https://github.com/ikyumad/Larp-Pascal/issues (card, CPU, RAM, launcher options, fps).
- Video memory is short: the game fills nearly all of a 6 GB card (about 5.0 to
  5.3 GB of a 5.0 to 5.2 GB budget at 1080p, with about 1.1 GB in shared memory), and
  16 GB of RAM is close to the limit. Turning XeSS-FG frame generation off frees about
  200 MB.

License: GPL-3.0-or-later. Credits: CREDITS.txt. Third parties: THIRD-PARTY-NOTICES.txt.
Source: https://github.com/ikyumad/Larp-Pascal/tree/{{VERSAO}}
