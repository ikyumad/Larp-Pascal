# Larp Pascal

🌐 [Português (BR)](README.md) | **English**

> [!NOTE]
> **Found a problem? Your help is essential.** If you downloaded Larp Pascal and something went wrong (it does not open, closes by itself, shows a broken image, freezes), [open a **New issue**](https://github.com/ikyumad/Larp-Pascal/issues/new) describing what happened and attach your **`play.log`**. That file is what we use to find the cause of the error, fix it and update the project.
>
> The file is at `logs\play.log`, inside the Larp Pascal folder. **Grab it before you open the game again:** it is rewritten on every launch. The log may show your Windows user name in the folder path; replace it before sending, if you prefer.


> [!IMPORTANT]
> **The CPU is a bottleneck, together with the graphics card.** On the PC used to develop Larp Pascal, the CPU (Ryzen 5 3600) reaches 100% while the game runs, and so does the graphics card (GTX 1060 6 GB). That is why the frame rate is still low.
>
> **Do you have a better machine (faster graphics card and CPU)?** Download it, test it and tell us how it went in a [GitHub issue](https://github.com/ikyumad/Larp-Pascal/issues): card, CPU, RAM, launcher options and fps. We have no measurements on better machines yet, and your test helps the project know how much can be gained.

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
- **1070, 1070 Ti, 1080 and 1080 Ti:** they are faster and have more memory, so performance may be better than on the 1060. We have no measurements yet. On the development PC the CPU (Ryzen 5 3600) reaches 100% and is also a bottleneck; on a machine with a better card and CPU the gain may be larger. If you have one, test it and tell us in an issue.

**Tried it?** Open an [issue](https://github.com/ikyumad/Larp-Pascal/issues), even if it did not work. Tell us your card, CPU, RAM, launcher options and the fps with frame generation off. If you can, attach `logs\play.log`. It shows your folder's path, which may contain your Windows user name: replace it first if you prefer.

## Current version: v1.2

[**Download Larp-Pascal-v1.2-GTX10.zip**](https://github.com/ikyumad/Larp-Pascal/releases/download/v1.2/Larp-Pascal-v1.2-GTX10.zip) · [Notes and SHA256SUMS.txt](https://github.com/ikyumad/Larp-Pascal/releases/tag/v1.2) · [Build guide](BUILD.md) · [All versions](https://github.com/ikyumad/Larp-Pascal/releases)

Fixes the "list did not close" crash (which v1.1 had not fixed), brings the full F9 panel, the launcher with 4 presets and the ↻ Update button, and shows video memory in detail on the panel. Checked in the game on a GTX 1060 6 GB. v1.1 stays available.

### What's new in v1.2

**Stability**

- **No more "list did not close" crash (`0x80004005`).** v1.1 only had a guard that dropped the frame and carried on; the cause (a race when looking up the mesh pipeline twice) is now fixed. This is the fix for the interior/streaming crash from [issue #1](https://github.com/ikyumad/Larp-Pascal/issues/1).
- **Fewer mesh flushes per frame:** mesh batches stay open across barriers that write nothing.

**Speed and CPU**

- **About 800 ray tracing program runs per frame are no longer made** (they do nothing on cards without ray tracing), and recording threads get higher priority. Measured at 720p Ultra Performance: 58.1 → 48.0 ms per frame (17.2 → 20.8 fps).
- **No more 14 fps lock:** sending the frame to the card no longer waits for vsync (`LARP_NO_TEARING=1`), which kept `Present` stuck at about 71 ms.
- **Faster translator** (`LARP_FAST_BUF_ADDR=1`, `LARP_SHADER_D2=1`) and denormal flush (`LARP_DENORMALS=flush`), now in all 4 launcher presets.
- **Simulation step cap** (`LARP_SIM_STEP_CAP_MS=150`): below 15 fps the game no longer goes into slow motion.
- **On the GTX 1060, the frame rate is still limited by the CPU and the card**, both at 100% (see [Current limits](#current-limits)).

**Picture**

- **New replacement shaders for indirect light** (from LarpCity: FinalGather, ScreenProbes and material masks) and a **structured composite for `6318f669` (PS_CompositeNMB)** with the offsets fixed — the red screen was a bug in those offsets.
- **LumeGX shaders removed** from the package (they were already off by default in v1.1).

**F9 panel**

- **Full telemetry:** CPU and graphics card, real fps and fps with FG in green beside it, frame time, graph, session average/min/max, 1% low and 0.1% low, PC vs game CPU/RAM/VRAM/GPU usage, VRAM per pool and system.
- **F9 in 3 states:** Off → Basic → Full → Off.
- **VRAM with names:** descriptor heap pools, swap chain and PSOs, SDK lines (XeSS, XeSS-FG, FSR-FG, MVFG) and the "not named by any pool" line only for the rest.

**Launcher v1.2**

- **4 presets:** Performance, Light, Xbox Series S Native and Xbox Series X Native, all with the keys tested on 29/12.
- **↻ Update button:** downloads the latest GitHub release, checks the SHA-256 and keeps `user.env`, `user.ps1`, `settings.ini`, saves, cache and logs.
- **XeSS-FG through the tested path** (`LARP_XESS_FG=2` with `LARP_FRAME_GENERATION=off`).

<details>
<summary>v1.1 — steady light inside houses and shops, protection against a rare crash</summary>

### What's new in v1.1

**Picture**

- **No more blown-out doors and windows inside houses and shops.** A room's indirect light slowly died out, and the game's automatic exposure kept rising to make up for it. Interiors now keep a share of the light outside (`LARP_AMBIENT_ROOM`). In the same house the exposure now holds steady instead of rising thousands of times in front of a dark corner.
- **No more neon look on doors and beds near daylight.** The sky lit them as if there were no wall in between; indoors that light now has a limit (`LARP_AMBIENT_INSIDE`).
- Checked in the game by day, in a house and a shop, and at night, indoors and on the street, with no return of the jagged night light.

**Stability**

- **Protection against a rare crash** (`0x80004005`, "list did not close"). If the card refuses a command list, Larp sends an empty one in its place and the game goes on. The cause is unknown, and the crash has not happened again since.

**CPU**

- **Sending frames to the card: 12.7 → 3.0 ms**, with the copies on a thread of their own.
- **Repeated texture lookups: about 40,000 → 10,000 per frame.**
- **This has not raised the frame rate measurably yet.** The limit is now elsewhere: recording the draws, and the card itself.

</details>

<details>
<summary>v1.0 — steady night light, less video memory, faster frames</summary>

**Picture**

- **No more jagged light patches at night.** Without ray tracing, the indirect light was estimated from what was on screen, so it flared when the camera turned. It is now a slow, steady mean (`LARP_AMBIENT_STEADY`). Confirmed on the street and inside shops.

**Video memory**

- **Geometry pool: 321 → 171 MB.** Draws share two linear arenas instead of a fixed 4 MB slot each, with a guard that shrinks the batches if an arena ever fills up.
- **Memory copies: about 750 → 630 MB**, without the shared blocks that only wasted memory on this card.
- **Alt+Tab no longer leaves the game at 1 to 3 fps.** Geometry now has high priority in video memory. It dips and comes back.

**Speed**

- **3 to 10% less time per frame than the code of v1.0-beta1**, same street, resolution and upscaler ([table](#measured-performance)).
- Culled triangles are dropped before drawing, about half as many command lists per frame, new shader optimizer and less waiting between CPU threads.
- **Object detail matched to the render resolution.** The game picks it for 1080p while the upscaler renders less. It was 1 to 7% faster in our test, with no difference noticed in the picture. On by default; turn it off in *Advanced*.

**Launcher**

- Clear language button (Português / English), remembered at once.

</details>

<details>
<summary>v1.0-beta1 — first version for GTX 10</summary>

- **No black holes in characters:** slow-path mesh positions are now stored as exact, so the color and depth passes agree.
- **AMD-only paths off**, which caused blown-out colors on the GTX 1060.
- **One read per draw for the view-shift table (`LARP_SHIFTS_TABLE`):** 2.04 → 0.16 ms in a synthetic test, same values read.
- **Cheaper console multiply (`LARP_HOST_FLOAT=27`)**, with no proven FPS gain on its own.
- **Parts of Larp-Navi v17.0:** `LARP_MESH_SPLIT_POOL`, `LARP_COALESCE_LAYER_LISTS`, `LARP_INFLATE_CACHE_MB`, `LARP_DSP_ASYNC` and the `mimalloc` low-RAM tuning.
- **Own launcher (`Larp Pascal.exe`)**

</details>

## Measured performance

GTX 1060 6 GB, Ryzen 5 3600, 16 GB RAM, Xbox Series S preset, 1080p output, XeSS Quality (1280×720 internal). Real frames, generated ones not counted.

| Comparison | Before | After |
|---|---|---|
| Idle indoors, ~8,460 draws, XeSS-FG 2x (v16.9.1 with the hole fix → with the v17 parts) | 8.81 fps | **9.60 fps** |
| 6,500 fast draws, XeSS-FG 2x → frame generation off | 9.66 fps | **11.39 fps** |

Free play, not a fixed benchmark.

**v1.0-beta1 → v1.0**, same street at night, frame generation off:

| Same street at night, 1080p, XeSS Quality, frame generation off | Code of v1.0-beta1 | v1.0 |
|---|---|---|
| 4,500 to 6,000 draws per frame | 74.0 ms (13.5 fps) | **70.7 ms (14.1 fps)** |
| 6,000 to 7,500 draws per frame | 80.1 ms (12.5 fps) | **72.4 ms (13.8 fps)** |

**With XeSS-FG 2x** (1080p, XeSS Quality, matched object detail):

| Scene | Real fps | Fps on screen |
|---|---|---|
| Standing in the street | about 15 | **30** |
| Driving through the city | about 13 | **26** |

"On screen" counts the generated frames. The game still responds at the real rate.

**v1.2, measured on 29/12** (Xbox Series S Native preset, 1080p, XeSS-FG 2x):

| Test | Real fps | Fps on screen | Card | Video memory |
|---|---|---|---|---|
| XeSS Quality (1280×720 internal), 15 min | 12.6 to 13.8 | about 25 | 97 to 100% | 5.2 to 5.36 GB of a 5.0 to 5.2 GB budget |
| XeSS Balanced (58% internal), 20 min with launcher v1.2 | 12.6 to 15.0 in the world (median ~14) | about 26 to 30 | about 100% | 5.1 to 5.2 GB of a 4.9 to 5.1 GB budget |

**v1.1 → v1.2, 720p Ultra Performance** (Round 30, same street, similar draw counts): 58.1 → 48.0 ms per frame (17.2 → 20.8 fps).

**Video memory is tight:** on a 6 GB card the game uses almost the whole budget — in the last session, about 5.1 to 5.2 GB used against a 4.9 to 5.1 GB budget (above budget at several moments) — and another ~1.1 GB of memory shared with the card, which comes from the PC's RAM. XeSS and XeSS-FG use about 400 to 490 MB inside Intel's SDKs, which the port does not control; turning frame generation off frees about 200 MB. The F9 panel shows VRAM per pool, including those SDK lines.

### Current limits

- **30 native fps is the goal, not the current state.** Expect about 13 to 16 real fps on a GTX 1060 6 GB at 1080p with XeSS Quality. With XeSS Balanced, the 29/12 measurement was 12.6 to 15.0 real fps in the world (median ~14; about 26 to 30 on screen with XeSS-FG 2x): the bottleneck is the CPU and the card, not just the internal resolution.
- **The CPU is a bottleneck, together with the graphics card.** On the development PC, the CPU (Ryzen 5 3600) reaches 100% while the game runs, and so does the card (GTX 1060 6 GB). A better machine (faster graphics card and CPU) may therefore run better — we have no measurements yet. If you have one, test it and tell us in an [issue](https://github.com/ikyumad/Larp-Pascal/issues).
- **No ray tracing on these cards.** The indirect light is a stand-in: more uniform than the console's, and it takes up to about 20 seconds to settle when you enter a much brighter or darker place. A faint blue tint may remain near windows.
- **Video memory is short:** the game fills nearly all of a 6 GB card — in the last session, about 5.1 to 5.2 GB used against a 4.9 to 5.1 GB budget (above budget at several moments), with about 1.1 GB in shared memory — and 16 GB of RAM is close to the limit. When the card goes over budget, the port lowers the detail of far streamed textures (up to 2 of 4 levels) and in some places the street looks blurry for a few seconds until memory is freed; this is still being optimized. Turning XeSS-FG frame generation off frees about 200 MB.
- At high speed through streets you have not visited yet, the road can look blurry for a few seconds until its texture loads.
- MVFG leaves a trail behind the car and the character at speed.
- One graphics card hang (`0x887A0006`) happened once during development, with the code of v1.0-beta1. It was not reproduced and its cause is unknown.
- Other GTX 10 cards are untested. See [what to expect from the other cards](#i-have-a-gtx-10-card-will-it-work-on-mine).

## Install

1. Download the ZIP from [Releases](https://github.com/ikyumad/Larp-Pascal/releases) and compare `Get-FileHash .\Larp-Pascal-v1.2-GTX10.zip -Algorithm SHA256` with `SHA256SUMS.txt`.
2. Unblock it in *Properties* and extract into a new folder. To keep your saves, copy `data\` from the old folder before the first launch.
3. Open **`Larp Pascal.exe`**, point it to the folder with `game_scarlett_master.exe` and press **Play**. The first launch compiles shaders and can take 40 minutes or more. In v1.2, the launcher's **↻ Update** button downloads and installs the latest release, checks its SHA-256 and keeps your files.

Requires Windows 10/11 x64, an AVX2 CPU, 16 GB RAM and the [Visual C++ Redistributable 2015–2022 x64](https://aka.ms/vs/17/release/vc_redist.x64.exe).

## Credits and license

Built on Larp-Navi (Caique V, kazin1898), LarpCity, larp-nomesh-patch and the projects in [CREDITS.md](CREDITS.md). Their full commit history is kept in this repository. Licensed under **GPL-3.0-or-later**, see [LICENSE](LICENSE).
