# Larp Pascal

🌐 [Português (BR)](README.md) | **English**

**Larp Pascal** is a fork of [Larp-Navi](https://github.com/kazin1898/Larp-Navi) tuned for NVIDIA Pascal cards (GTX 10 series), which have no hardware Mesh Shaders or ray tracing. Larp-Navi itself builds on [LarpCity](https://github.com/larpcity/larp) with the **larp-nomesh-patch**.

The package contains no game files. You need your own legal copy. The project is not affiliated with the game's developer or publisher.

## Current version: v1.0-beta1

[**Download Larp-Pascal-v1.0-beta1-GTX10.zip**](https://github.com/ikyumad/Larp-Pascal/releases/download/v1.0-beta1/Larp-Pascal-v1.0-beta1-GTX10.zip) · [Notes and SHA256SUMS.txt](https://github.com/ikyumad/Larp-Pascal/releases/tag/v1.0-beta1) · [Build guide](BUILD.md)

> **Beta:** the newest optimization (`LARP_SHIFTS_TABLE`) passed the automated tests and a synthetic test on a GTX 1060, but has not been measured in the game yet.

- **No black holes in characters:** slow-path mesh positions are now stored as exact, so the color and depth passes agree.
- **AMD-only paths off**, which caused blown-out colors on the GTX 1060.
- **One read per draw for the view-shift table (`LARP_SHIFTS_TABLE`):** 2.04 → 0.16 ms in a synthetic test, same values read.
- **Cheaper console multiply (`LARP_HOST_FLOAT=27`)**, with no proven FPS gain on its own.
- **Parts of Larp-Navi v17.0:** `LARP_MESH_SPLIT_POOL`, `LARP_COALESCE_LAYER_LISTS`, `LARP_INFLATE_CACHE_MB`, `LARP_DSP_ASYNC` and the `mimalloc` low-RAM tuning.
- **Own launcher (`Larp Pascal.exe`)** in Portuguese and English.

## Measured performance

GTX 1060 6 GB, Ryzen 5 3600, 16 GB RAM, Xbox Series S preset, 1080p output, XeSS Quality (1280×720 internal). Real frames, generated ones not counted.

| Comparison | Before | After |
|---|---|---|
| Idle indoors, ~8,460 draws, XeSS-FG 2x (v16.9.1 with the hole fix → with the v17 parts) | 8.81 fps | **9.60 fps** |
| 6,500 fast draws, XeSS-FG 2x → frame generation off | 9.66 fps | **11.39 fps** |

30 native fps is the project's goal, **not** its current state. Only a GTX 1060 6 GB has been tested.

## Install

1. Download the ZIP from [Releases](https://github.com/ikyumad/Larp-Pascal/releases) and compare `Get-FileHash .\Larp-Pascal-v1.0-beta1-GTX10.zip -Algorithm SHA256` with `SHA256SUMS.txt`.
2. Unblock it in *Properties* and extract into a new folder.
3. Open **`Larp Pascal.exe`**, point it to the folder with `game_scarlett_master.exe` and press **Play**. The first launch compiles shaders and can take 40 minutes or more.

Requires Windows 10/11 x64, an AVX2 CPU, 16 GB RAM and the [Visual C++ Redistributable 2015–2022 x64](https://aka.ms/vs/17/release/vc_redist.x64.exe).

## Credits and license

Built on Larp-Navi (Caique V, kazin1898), LarpCity, larp-nomesh-patch and the projects in [CREDITS.md](CREDITS.md). Their full commit history is kept in this repository. Licensed under **GPL-3.0-or-later**, see [LICENSE](LICENSE).
