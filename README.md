# Larp-Navi

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Base: LarpCity v1.3.1-amd-rc.4](https://img.shields.io/badge/base-LarpCity%20v1.3.1--amd--rc.4-informational)](https://github.com/larpcity/larp)
[![Target: AMD RDNA 1 (Navi 10 / 14)](https://img.shields.io/badge/target-AMD%20RDNA%201%20(RX%205000)-red)](CREDITS.md)

**Larp-Navi** is a community fork of [**LarpCity (`larpcity/larp`)**](https://github.com/larpcity/larp) focused on **AMD RDNA 1 (Navi 10 / Navi 14 — RX 5500 XT, RX 5600 XT, RX 5700, RX 5700 XT)** and GPUs without hardware Mesh Shaders or hardware Ray Tracing.

It combines **LarpCity `v1.3.1-amd-rc.4`** with **`larp-nomesh-patch`** and a series of RDNA 1-specific compiler, GPU runtime, VRAM compaction, Async Compute, and upscaling optimizations (`rdna1/v2-fast` up through `v16.4`).

> **Disclaimer:** **This repository contains no game files, code, or assets.** You need your own copy of the game. This project is not affiliated with or endorsed by the game's developer or publisher.

---

## Latest Release: v16.4

[**Larp-Navi v16.4**](https://github.com/kazin1898/Larp-Navi/releases/tag/v16.4) ships **`Larp-Navi-v16.4-RDNA1.zip`**, a complete ready-to-play package: `bin\larp.exe` v16.4 with its runtime files (`D3D12\` Agility SDK, `fsr\`, `xess\`, `dxil.dll`, `shader-replace\`), the [launchers](#steam-launchers-optional), the `.cmd` launchers and profiles, `LEIA-ME.txt` (pt-BR), `README.txt`, `CREDITS.txt` and `THIRD-PARTY-NOTICES.txt` with every bundled license. No existing Larp package is needed. The release also keeps a standalone update (`larp.exe`, `larp.pdb`, `Larp-Navi-launchers-v16.4.zip`) for existing packages, and `SHA256SUMS.txt`. Release assets never include game files, saves, settings, or caches.

## Changelog (v16.x)

### v16.7 — Combined test build: LumeGX-RDNA1 and larp-more-better ports, GPU upload heaps on 23H2 (local, not released)
Everything below is **on by default** for play testing; each line is the kill switch to put in `user.env`.
- **BCPack AVX2 decoder** (larp-more-better `309fb14`): byte for byte the same output as the previous decoder (tests). `LARP_BCPACK_AVX2=0`. The decoded-result store under `cache\dstorage` is rebuilt once.
- **Mip/loaded textures made on the detiling thread** (larp-more-better `309fb14`): `LARP_MIPS_PRECREATE=0`.
- **Depth twins kept** (LumeGX-RDNA1 `d9b9e5e`): copies between a depth texture and its twins left out where both already match. `LARP_TWIN_KEEP=0` (`census` only counts).
- **8 LumeGX-RDNA1 shader replacements** (`d9b9e5e`, SonicRaT's shaders, LumeGX-RDNA1 #45): composite, exposure histogram, deferred and cloth lighting, local-light shadow masks. `LARP_LUMEGX_REPLACE=0` (or a list of hashes).
- **GPU upload heaps on Windows before 24H2** (`D3D12GPUUploadHeapsOnUnsupportedOS`, needs Developer Mode and Resizable BAR) and every path that uses them: `LARP_GPU_UPLOAD_HEAPS=0` (all paths), `LARP_UPLOAD_HEAPS_OPT_IN=0` (do not ask).
- **Fed graphics heap in card memory the CPU maps** (LumeGX-RDNA1 `d9b9e5e`, from ka1qux/clancy-larp): `LARP_FED_MAPPED=0`.
- **Hitch flight recorder** (larp-more-better `5c6340c`): every frame of 100 ms or more writes a headline and the last frames to `logs\play.log`, with a hitch histogram every minute and at exit. `LARP_FLIGHT_RECORDER=0`; `LARP_FLIGHT_RECORDER_MS` sets the threshold.
- Off unless asked: `LARP_PHASE_LOG=<csv>`, `LARP_SAMPLE=<start s>,<seconds>` (in-process sampling profiler, LumeGX-RDNA1), `LARP_RECORD_TIMES=1` (LumeGX-RDNA1).
- None of these switches invalidates the warm pipeline manifest except `LARP_LUMEGX_REPLACE`, which changes shader code. Details in [`docs/environment-variables.md`](docs/environment-variables.md).

### v16.4 — Hide the cursor while playing with a controller (`0ec16b3a`)
- **`LARP_HIDE_CURSOR=auto|always|never`** (default `auto`): while the mouse is not captured (game start, the world map, and after closing the map), the Windows cursor is hidden over the game window whenever the last pointer input came from a controller. Moving the mouse at least 4 px or clicking shows it again, and the next controller input hides it. `always` hides it over the game at all times; `never` keeps the v16.3 behavior. The title bar and window borders keep the normal cursor.
- **`LARP_KBM=0`** (also `off`, `false`, `no`, `desligado`): mouse and keyboard stop being game input (controller only). It forces pad mode (no Raw Input, mouse capture, map mouse, or mouse camera), no keyboard key reaches the title, and the cursor stays hidden over the game. The runtime F10 menu still reads the keyboard. Without the variable nothing changes.
- Input code only (`crates/larp-hle/src/modules/gameinput/`) plus [`docs/environment-variables.md`](docs/environment-variables.md); no rendering changes. Tests: `larp-hle` 435 passed (including 4 new cursor/KBM tests), `larp-gpu` 663 passed.
- In-game verification with a controller is still pending.

### v16.3 — PREP_FAST_BATCH shader fix for the AMD per-lane root-constant bug (`42d0fca2`)
- **Root cause:** on the AMD driver 32.0.21045 (RX 5500 XT), a dynamic index into root constants that differs per lane (`items[i >> 1]`) is treated as uniform, so each `PREP_FAST_BATCH` dispatch only wrote its first 2 items; items 3+ kept indirect args from an earlier draw. FXC emits correct DXBC (`dynamicIndexed`), so the defect is in the driver.
- **Fix (shader only, no host changes):** each lane selects its own `uint4` with an `[unroll]` loop over constant indices, so the DXBC becomes `immediateIndexed` and no per-lane dynamic indexing is left for the driver.
- The v16 PREP grouping is back as an opt-in only, `LARP_MESH_PREP_GROUP=1` (clean with the fixed shader, but no fps gain measured). The default keeps the v16.2 order.
- New GPU test `prep_fast_batch_writes_every_item_of_a_full_dispatch` (`#[ignore]`, needs a D3D12 GPU): fails with the v16.2 shader (52 wrong slots), passes with v16.3.
- In-game (FG off): 14.0 fps, clean over a 685 s stability run, no `0x887A0006`.

### v16.2 — Revert the v16 PREP_GROUP (graphical glitches and GPU hangs) (`abc6dd9f`)
- The v16 `PREP_FAST_BATCH` grouping (shadow base + 32-bit offset, sorted by `args_base`) packed up to 26 items per dispatch and triggered the driver bug above: stretched geometry, car bodies disappearing, flickering sky, and GPU hangs (`DXGI_ERROR_DEVICE_HUNG 0x887A0006`) in 3 of 7 test runs with it versus 0 of 11 without.
- Reverted to the v15 addressing (16-byte-aligned root SRV address, title order) through `mesh_emu::indirect_args_root`. Everything else from v16 is kept.
- If you added `LARP_MESH_EMU_BATCH_LIMIT=1` to `user.env` as a workaround for the v16 glitches, remove it: v16.2 runs at 7.7 fps with it and 14 fps without.
- In-game: 14.1 fps FG off (724 s in the world, no device removal); XeSS-FG 2x 13.4 real / ~26.9 presented fps.

Earlier: **v16** (`3c17f8c3`) VRAM reclaim (alias-pool/copyheaps/ownedslab) and MeshEmu Turbo; **v15** (`26cb0882`) native SM 6.2 half/i16 DXIL (`LARP_NATIVE_F16=1`).

---

## Performance (measured)

Test system: Ryzen 5 5500, 16 GB RAM, Radeon RX 5500 XT 8 GB (Navi 14), AMD driver 32.0.21045.29003. Preset: **Xbox Series S native** (stock in-game settings, no cuts), **1920×1080**, **AMD FSR 3.1 Native AA (100%)** unless noted. Scene: fixed save, parked car at a gas station at dusk, idle camera (no driving), warm pipeline cache. "Real" is rendered frames per second; "presented" includes generated frames.

| Build | Upscaler / frame generation | Real fps | Presented fps |
|---|---|---|---|
| v16 (`3c17f8c3`) | FSR 3.1 Native AA, FG off | 13.2 (with the v16 glitches) | = real |
| v16.2 (`abc6dd9f`) | FSR 3.1 Native AA, FG off | 14.1 (median 14.0, min 13.3 over 724 s) | = real |
| v16.2 (`abc6dd9f`) | FSR 3.1 Native AA + XeSS-FG 2x + XeLL | 13.4 | ~26.9 |
| v16.2 (`abc6dd9f`) | XeSS Quality (67%), FG off — data point, lower internal resolution | 16.4 | = real |
| v16.3 (`42d0fca2`) | FSR 3.1 Native AA, FG off | 13.7–14.0 (3 runs) | = real |

v16.4 only changes input/cursor code and was not benchmarked separately.

**Where the time goes** (v16.3, FG off, GPU timestamps): the frame is **GPU-bound at ~72 ms** with the graphics queue ~97% busy, while the CPU prepares a frame in ~5 ms. About 60 ms is the game's own 1080p rendering (game compute 25–27 ms, emulated mesh-shader geometry 18–21 ms for ~20 M primitives per frame, regular draws 7–9 ms, RTGI probes ~5 ms, FSR ~2.5 ms); the runtime's own overhead is ~8–10 ms.

### Known Limitations
- **~14 real fps at native 1080p on the RX 5500 XT, GPU-bound.** Even removing all runtime overhead would leave ~62 ms per frame (~16 fps); our estimate for the remaining image-identical optimizations is ~15–16 real fps. 30 real fps is not reachable on this GPU without lowering image quality.
- XeSS-FG 2x roughly doubles presented frames (~25–27 fps), but the real frame rate stays ~13–14 fps.
- **Stutters under investigation:** multi-second hitches were seen late in long sessions while the GPU was mostly idle; suspected streaming of new map areas and RAM pressure (16 GB system). Not confirmed yet.
- Only tested on an RX 5500 XT; other RDNA 1 cards are untested.
- The first launch after replacing `larp.exe` can be slower while the pipeline cache is reloaded for the new build.

---

## Steam Launchers (optional)

Two small Windows launchers sit in the package root (next to `series-s.cmd`) and can be added to Steam as non-Steam games. Source in [`launcher/`](launcher/) (C#, built with the .NET Framework 4 `csc.exe` that ships with Windows).

- **`Larp-Navi.exe`** — one click, no console window. Applies the same preset as the interactive selector choices `2 / 8 / 1`: Xbox Series S native + AMD FSR 3.1 Native AA + Intel XeSS-FG 2x + XeLL. It rewrites `user.env`, switches `data\7952987A\settings.ini` to the stock preset (keeping the RDNA 1 ini in `settings.rdna1.ini`), runs `bin\launch.ps1 -SeriesS`, waits for the game to close, and returns its exit code. Log: `logs\larp-navi-launcher.log`.
- **`Larp-Navi Seletor.exe`** — a window with the same steps as the `.cmd` selector (preset, upscaler, frame generation) plus **step 4/4, mouse and keyboard on/off**. Navigable with keyboard, mouse, or an XInput controller (A/Start = play, B = back). Remembers the last choice in `Larp-Navi Seletor.ini`. Log: `logs\larp-navi-seletor.log`.
- **First run:** if `game-dir.txt` is missing or does not point to a folder with `game_scarlett_master.exe`, both launchers open the Windows folder picker and save the chosen folder to `game-dir.txt` the same way `configure.cmd` does, then continue. With a valid `game-dir.txt` nothing changes.
- **`--sem-mouse`** (either launcher, e.g. in Steam launch options): turns mouse and keyboard off in the game by appending `LARP_KBM=0` to `user.env`. The Seletor opens with "Desligado" preselected.
- Both launchers rewrite `user.env` and `settings.ini` on every launch, so custom lines and F10 changes saved there are lost; use `series-s.cmd` for custom/A-B setups.
- Steam: *Add a Game → Add a Non-Steam Game → Browse…*, pick the exe, and make sure *Start In* is the package folder. To navigate the Seletor with a DualSense, keep Steam Input on (it is presented as XInput); if the game then shows doubled buttons, disable Steam Input for that shortcut. The Steam overlay may not appear because the game runs as a child process.
- Generated `user.env`/`settings.ini` output was checked against the original `.cmd` selector (189 of 189 combinations identical). Controller navigation and Steam overlay/Steam Input behavior were not verified by us.

---

## Highlights & RDNA 1 Optimizations (`v1` -> `v14.3`)

### Software Mesh Shader Emulation & FastMesh (98%+ Coverage)
- **`larp-nomesh-patch` (`mesh_emu`)**: Compute + Unpack VS software emulation for GPUs lacking hardware Mesh Shaders, tuned with ring sizing (`LARP_MESH_EMU_RING=32`), PS UAV batching, root delta (`LARP_MESH_ROOT_DELTA=1`), and `SV_Position` reuse in `unpack_vs`.
- **FastMesh on AMD (`LARP_MESH_FAST=1`, `LARP_MESH_FAST_AMD=1`)**: Lowers eligible mesh programs directly to vertex shaders with 3-phase batched draws, uniform SOP mask tracking, EXEC-narrowed & lane-copied support, and batched single-wave `PREP_FAST` (Wave32) — unlocking **98.1%** of mesh shaders on RDNA 1.
- **Stage-Scoped Enhanced Barriers (`LARP_MESH_EMU_SYNC=precise`)**: Replaces draining legacy barriers and null UAV barriers in `flush_batch` with stage-scoped Enhanced Barriers, paired with global barrier deduplication/merging (`LARP_BARRIER_MERGE=1`).

### True Hardware Async Compute & Pipeline Scheduling
- **True Async Compute on RDNA 1 (`LARP_ASYNC_COMPUTE=1`, `LARP_SUBRENDER_WORKERS=5`)**: Enables hardware compute queue overlap with COMPUTE-list Enhanced Barrier layout/sync/access sanitization and graphics-only state guards.
- **Stutter & Hitch Elimination**: `LARP_PIPELINE_NO_HOLD=1`, bounded live wait (`LARP_LASTING_LIVE_WAIT_MS`), cull-first pipeline priority (`LARP_CULL_FIRST=1`), pager backoff (`LARP_PAGER_BACKOFF=1`), and EcoQoS disabled.

### Intel XeSS 3.0 SR + HDR Sanitizer + XeSS-FG / XeLL
- **Intel XeSS Super Resolution (DP4a)**: Full `libxess.dll` integration (`LARP_UPSCALER=xess`) alongside AMD FSR 3.1 (`LARP_UPSCALER=fsr`), DLSS, and DittoSR.
- **1-Pass HDR NaN/Inf Color Sanitizer (`LARP_XESS_SANITIZE=1`, v14.3)**: Repairs NaN, Inf, negative, and FP16-overflow texels via a clean 3x3 neighbor average right before `xessD3D12Execute` without altering valid pixels — eliminating neon cyan/blue/purple/white bloom blowups on Intel XeSS DP4a.
- **Frame Generation**: Supports **Intel XeSS-FG + XeLL** (`LARP_FRAME_GENERATOR=xess`, `LARP_XESS_FG=2..4`), **AMD FSR 3.1 FG**, and **MVFG** (`2x`–`6x`).

### Shader Compiler & RDNA Native Float Fast-Paths
- **DXIL Optimizer Passes**: `INT_RANGE`, `IDIOMS`, `GUARDS`, `WIDE`, `DOM_LOADS`, `amd_branches` Radeon driver workarounds, and `LARP_KILLS_GO_ON`.
- **Native RDNA Float & F16 (`LARP_RDNA_FLOAT=1`, `LARP_F16_HW_CVT=1`)**: Hardware `MAX_MIN`, `MED3`, `Saturate`, `FRACT`, bounded `LEGACY`, and bit-exact `f16native` / HW F16 conversions.
- **Smart L0 Cache Recovery (`LARP_COHERENT_VIEWS=smart`)**: Preserves visual stability without full L0 cache thrashing.

### 8 GB VRAM Management & Anti-Spill
- **Texture Heap Compaction (`LARP_COMPACT_TEXTURES=1`)** with near-band protection, `LARP_SHADOW_SLABS=1`, staging sweeper cap, heap OOM retry / emergency release, and DXIL memory shedding (`LARP_SHED_DXIL=1`).
- **Native Total Pool + Large-Category Scaling (`LARP_STREAM_NATIVE_POOL=1`)**: Preserves the native total streaming pool while scaling large categories (>32 MiB) to fix streaming starvation, texture pop-in, and `+0x2279daa` deadlocks on 8 GB cards.

### Lighting, Non-RT Cleanup & Dynamic Scaling
- **Clean Non-RT GI / ScreenProbes**: `LARP_EMPTY_WALKS=1`, `LARP_AMBIENT_CHROMA_SCRUB=1`, indirect `CS_RayMiss` skip, and safe ambient cardzones without fireflies or speckles.
- **Aura Dynamic LOD & Density Hooks**: Median/floor `LARP_DYN_LOD`, `LARP_MIP_BIAS=auto-soft`, `LARP_CROWD_DENSITY`, and `LARP_TRAFFIC_DENSITY`.
- **Release Build Optimization**: Fat LTO + `target-cpu=x86-64-v3`.

---

## Quick Start (RDNA 1)

**Download the zip → extract → open `Larp-Navi Seletor.exe` → choose the game folder → Play.**

1. Download **`Larp-Navi-v16.4-RDNA1.zip`** from the [latest release](https://github.com/kazin1898/Larp-Navi/releases/latest). Right-click it → *Properties* → *Unblock*, then extract it to a folder you own (not *Program Files*: the package keeps its cache, logs and saves inside itself).
2. Open **`Larp-Navi Seletor.exe`**. On first run it asks for your own unpacked game folder (the one with `game_scarlett_master.exe`) and saves it in `game-dir.txt`, exactly as `configure.cmd` does.
3. Pick the preset, upscaler, frame generation and mouse/keyboard options and press **Jogar** (default `2 / 8 / 1`: Series S native + FSR 3.1 Native AA + XeSS-FG 2x). The first run is slow while shaders compile.

Requirements: Windows 10/11 x64, an AMD RDNA 1 GPU (tested only on an RX 5500 XT 8 GB), the Microsoft Visual C++ Redistributable 2015-2022 x64, and your own legal copy of the game. `LEIA-ME.txt` in the zip has the full guide in Portuguese (Steam, controls, logs).

**Updating an existing package instead:** download the standalone `larp.exe` and `Larp-Navi-launchers-v16.4.zip` from the same release and replace `bin\larp.exe`, `Larp-Navi.exe` and `Larp-Navi Seletor.exe`; saves, cache and `user.env` are kept. For a manual setup, copy [`tools/rdna1/user.rdna1.example.env`](tools/rdna1/user.rdna1.example.env) to `user.env` and start `series-s.cmd`.

### Recommended `user.env` Baseline (8 GB RDNA 1 — RX 5500 XT / 5600 XT / 5700 XT)

```ini
LARP_PIPELINE_NO_HOLD=1
LARP_PIPELINE_WAIT_MS=4
LARP_PRELOAD_THREADS=6
LARP_LASTING_LIVE_WAIT_MS=16
LARP_CULL_FIRST=1
LARP_MESH_FAST=1
LARP_MESH_FAST_AMD=1
LARP_MESH_EMU_SYNC=precise
LARP_MESH_EMU_MB=4
LARP_MESH_EMU_RING=32
LARP_MESH_ROOT_DELTA=1
LARP_OPT_SKIP_UNTOUCHED_LISTS=0
LARP_EMPTY_WALKS=1
LARP_AMBIENT_HYBRID=0
LARP_AMBIENT_SHADE=0
LARP_AMBIENT_CHROMA_SCRUB=1
LARP_PAGER_BACKOFF=1
LARP_SUBRENDER_WORKERS=5
LARP_ASYNC_COMPUTE=1
LARP_BARRIER_MERGE=1
LARP_SHADOW_SLABS=1
LARP_COMPACT_TEXTURES=1
LARP_SHED_DXIL=1
LARP_STREAM_NATIVE_POOL=1
LARP_RDNA_FLOAT=1
LARP_F16_HW_CVT=1
LARP_COHERENT_VIEWS=smart
LARP_XESS_SANITIZE=1
LARP_RESOLUTION=1920x1080
LARP_UPSCALER=xess
LARP_UPSCALER_SCALE=performance
```

Full documentation on setup, troubleshooting, controls, and environment variables is preserved in `docs/`:
- [Setup, Quick Start & Save Migration](docs/setup-and-quickstart.md)
- [Troubleshooting, Exit Codes & Crash Offsets](docs/troubleshooting-and-crashes.md)
- [Controls, Mouse & Keyboard, DualSense & Mods](docs/controls-and-input.md)
- [Frame Generation](docs/frame-generation.md)
- [CLI & Environment Variables Reference](docs/environment-variables.md)
- [Community FAQ](docs/faq.md)

---

## Building from Source

Requirements: Windows 10/11 x64, Rust (`stable`), Visual Studio 2022 C++ Build Tools, and Windows 10/11 SDK (`dxc.exe`, `dxil.dll`).

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable'
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --release -p larp
```

Notes:
- On first build, `crates/larp-gpu/build.rs` fetches and verifies the MIT-licensed FidelityFX SDK v2.4.0 shader files used by `patches/` (or run `tools\fetch-ffx.ps1` / set `LARP_FFX_DIR` for offline builds — see [`patches/README.md`](patches/README.md)).
- The Steam launchers are built with [`launcher/build.cmd`](launcher/build.cmd), which writes `Larp-Navi.exe` and `Larp-Navi Seletor.exe` one folder above it (in the package, the folder is `launcher-src\`).
- Redistributable runtime DLLs (`D3D12Core.dll`, `libxess.dll`, `libxess_fg.dll`, `libxell.dll`, `amd_fidelityfx_*.dll`, `nvngx_dlss.dll`) are **not** stored in this repository; place them beside `larp.exe` in `D3D12\`, `xess\`, `fsr\`, or `dlss\`.

---

## Credits & Upstream Projects

Larp-Navi is only possible thanks to the extraordinary work of the upstream projects and community forks it builds upon. See **[CREDITS.md](CREDITS.md)** for the complete per-project attribution table.

### Core Foundations & Direct Base Projects
- **[LarpCity (`larpcity/larp`)](https://github.com/larpcity/larp)** (`GPL-3.0-or-later`) — direct upstream base (`v1.3.1-amd-rc.4`, commit `2554c234`), core engine, AMD RC4 pipeline, UI/localisation, `LARP_KILLS_GO_ON` (`#3535`), compaction / native total pool (`#5691`), population density hooks (`@ZerefDragnee1l`), and all LarpCity maintainers & contributors.
- **[larp-nomesh-patch (`cgz12345/larp-nomesh-patch`)](https://github.com/cgz12345/larp-nomesh-patch)** (`GPL-3.0-or-later`) — software mesh-shader emulation (`mesh_emu` compute + unpack VS and FastMesh foundations) enabling pre-RDNA 2 GPUs to run the title.
- **[VIctory (`Marvisak/VIctory`)](https://github.com/Marvisak/VIctory)** (`GPL-3.0-or-later`) and **CNF (`larp` `1c2a608`, `GPL-3.0-or-later`)** — original upstream compatibility layer foundations.

### Community Forks & Ported Optimizations
- **[LumeGX-RDNA1 (`gabztoo/LumeGX-RDNA1`)](https://github.com/gabztoo/LumeGX-RDNA1)** (`GPL-3.0-or-later`) — `LARP_MESH_EMU_SYNC=precise` (adapted from `LARP_MESH_RECORDS_SYNC`), `LARP_EMPTY_WALKS=1`, and RDNA 1 population hook integration.
- **[victory-rx580 / Old Wolf (`bymsec/victory-rx580`)](https://github.com/bymsec/victory-rx580)** (`GPL-3.0-or-later`) — FastMesh vertex-shader lowering on AMD (`LARP_MESH_FAST_AMD`), `@lasting_wait` (`LARP_LASTING_LIVE_WAIT_MS`), and cull-first pipeline reference.
- **[Aura / aura-rx580 (`nogueiraaaabb/aura`)](https://github.com/nogueiraaaabb/aura)** (`GPL-3.0-or-later`) — `DYN_LOD` median/floor tuning, native AMD RDNA hardware float fast-paths (`LARP_RDNA_FLOAT`), and verified non-RT ScreenProbes skips.
- **[Vodka (`skuza-oss/vodka`)](https://github.com/skuza-oss/vodka)** & **`VGLALALA/vodka-rdna`** (`GPL-3.0-or-later`) — DXIL optimizer passes (`INT_RANGE`, `IDIOMS`, `GUARDS`, `WIDE`, `DOM_LOADS`), Radeon `amd_branches` workarounds (with `iceboerg00/larp-amd`, `LeagueRaINi` `larp-amd#1026`, `hodenbaer` `vodka#1489`), texture heap compaction (`#947`/`#1008`), native total pool, and `FAST_FP` / `f16native`.
- **[Larp-Fall (`Fall3D2/Larp-Fall`)](https://github.com/Fall3D2/Larp-Fall)**, **[MrEikka/jaxe](https://github.com/MrEikka/jaxe)**, and **[clancy-larp (`ka1qux/clancy-larp`)](https://github.com/ka1qux/clancy-larp)** (`GPL-3.0-or-later`) — Intel XeSS-SR 3.0 & Intel XeSS-FG / XeLL swapchain frame generation (`xess.rs`, `xefg.rs`), MultiQueue / batching inspiration.
- **[`cicicitroen/pascal-gtx10`](https://github.com/cicicitroen/pascal-gtx10)** (`GPL-3.0-or-later`) — non-RT ray clean-miss lowering and shader optimizations.
- **[Darner (`tyr0nsur/Darner`)](https://github.com/tyr0nsur/Darner)**, **[XCL (`ivall/xcl`)](https://github.com/ivall/xcl)**, **ReVIctory** (`staticman256`), **VIctory-Hydra** (`ToLIManl`), **VIctory-Belobug-AMD** (`beloooo`), **VIctory-7900XTX** (`avatarmanz`), **DILIH** (`cullfirst`), **GIMZZY larp V4** (`recguard.rs`), and **MiniXS**.
- **Third-Party SDKs**: [AMD FidelityFX SDK](https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK) (MIT), Intel XeSS / XeSS-FG / XeLL SDK, and Microsoft DirectX 12 Agility SDK.

---

## License

Licensed under **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)**. See [LICENSE](LICENSE).
