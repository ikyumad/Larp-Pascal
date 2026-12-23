# Larp Pascal

🌐 [Português (BR)](README.md) | **English**

**Larp Pascal** is a fork of [Larp-Navi](https://github.com/kazin1898/Larp-Navi) tuned for NVIDIA Pascal cards (GTX 10 series), which have no hardware Mesh Shaders or ray tracing. Larp-Navi itself builds on [LarpCity](https://github.com/larpcity/larp) with the **larp-nomesh-patch**.

The package contains no game files. You need your own legal copy. The project is not affiliated with the game's developer or publisher.

## I have a GTX 10 card. Will it work on mine?

So far, only the **GTX 1060 6 GB** has been tested. If you have another card of the series, feel free to download it and try: your test helps the project.

| Card | Memory | What to expect |
|---|---|---|
| GTX 1050 | 2 or 3 GB | **No guarantee.** Neither the launcher nor the game may open. |
| GTX 1050 Ti | 4 GB | **No guarantee.** Neither the launcher nor the game may open. |
| GTX 1060 6 GB | 6 GB | **Tested.** This is the development card. See [measured performance](#measured-performance). |
| GTX 1070 / 1070 Ti / 1080 | 8 GB | **Untested.** They may run better than the 1060. |
| GTX 1080 Ti | 11 GB | **Untested.** It may run better than the 1060. |

- **1050 and 1050 Ti:** video memory is the main risk. On the 1060 the game goes over 5.5 GB, far more than these cards have. If you want to try, start with 720p, XeSS Ultra Performance and frame generation off.
- **1070, 1070 Ti, 1080 and 1080 Ti:** they are faster and have more memory, so performance may be better than on the 1060. We have no measurements yet, and the CPU may also limit the gain.

**Tried it?** Open an [issue](https://github.com/ikyumad/Larp-Pascal/issues), even if it did not work. Tell us your card, CPU, RAM, launcher options and the fps with frame generation off. If you can, attach `logs\play.log`. It shows your folder's path, which may contain your Windows user name: replace it first if you prefer.

## Current version: v1.0-beta1

[**Download Larp-Pascal-v1.0-beta1-GTX10.zip**](https://github.com/ikyumad/Larp-Pascal/releases/download/v1.0-beta1/Larp-Pascal-v1.0-beta1-GTX10.zip) · [Notes and SHA256SUMS.txt](https://github.com/ikyumad/Larp-Pascal/releases/tag/v1.0-beta1) · [Build guide](BUILD.md)

> **Beta:** the newest optimization (`LARP_SHIFTS_TABLE`) passed the automated tests and a synthetic test on a GTX 1060, but has not been measured in the game yet.

- **No black holes in characters:** slow-path mesh positions are now stored as exact, so the color and depth passes agree.
- **AMD-only paths off**, which caused blown-out colors on the GTX 1060.
- **One read per draw for the view-shift table (`LARP_SHIFTS_TABLE`):** 2.04 → 0.16 ms in a synthetic test, same values read.
- **Cheaper console multiply (`LARP_HOST_FLOAT=27`)**, with no proven FPS gain on its own.
- **Parts of Larp-Navi v17.0:** `LARP_MESH_SPLIT_POOL`, `LARP_COALESCE_LAYER_LISTS`, `LARP_INFLATE_CACHE_MB`, `LARP_DSP_ASYNC` and the `mimalloc` low-RAM tuning.
- **Own launcher (`Larp Pascal.exe`)**

## Measured performance

GTX 1060 6 GB, Ryzen 5 3600, 16 GB RAM, Xbox Series S preset, 1080p output, XeSS Quality (1280×720 internal). Real frames, generated ones not counted.

| Comparison | Before | After |
|---|---|---|
| Idle indoors, ~8,460 draws, XeSS-FG 2x (v16.9.1 with the hole fix → with the v17 parts) | 8.81 fps | **9.60 fps** |
| 6,500 fast draws, XeSS-FG 2x → frame generation off | 9.66 fps | **11.39 fps** |

30 native fps is the project's goal, **not** its current state. Only a GTX 1060 6 GB has been tested: see [what to expect from the other cards](#i-have-a-gtx-10-card-will-it-work-on-mine).

## Install

1. Download the ZIP from [Releases](https://github.com/ikyumad/Larp-Pascal/releases) and compare `Get-FileHash .\Larp-Pascal-v1.0-beta1-GTX10.zip -Algorithm SHA256` with `SHA256SUMS.txt`.
2. Unblock it in *Properties* and extract into a new folder.
3. Open **`Larp Pascal.exe`**, point it to the folder with `game_scarlett_master.exe` and press **Play**. The first launch compiles shaders and can take 40 minutes or more.

Requires Windows 10/11 x64, an AVX2 CPU, 16 GB RAM and the [Visual C++ Redistributable 2015–2022 x64](https://aka.ms/vs/17/release/vc_redist.x64.exe).

## Credits and license

Built on Larp-Navi (Caique V, kazin1898), LarpCity, larp-nomesh-patch and the projects in [CREDITS.md](CREDITS.md). Their full commit history is kept in this repository. Licensed under **GPL-3.0-or-later**, see [LICENSE](LICENSE).
