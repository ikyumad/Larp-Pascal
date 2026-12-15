# Larp-Navi

[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg)](LICENSE)
[![Base: LarpCity v1.3.1-amd-rc.4](https://img.shields.io/badge/base-LarpCity%20v1.3.1--amd--rc.4-informational)](https://github.com/larpcity/larp)
[![Target: AMD RDNA 1 (Navi 10 / 14)](https://img.shields.io/badge/target-AMD%20RDNA%201%20(RX%205000)-red)](CREDITS.md)

**Larp-Navi** is a community fork of [**LarpCity (`larpcity/larp`)**](https://github.com/larpcity/larp) focused on **AMD RDNA 1 (Navi 10 / Navi 14 — RX 5500 XT, RX 5600 XT, RX 5700, RX 5700 XT)** and GPUs without hardware Mesh Shaders or hardware Ray Tracing.

It combines **LarpCity `v1.3.1-amd-rc.4`** with **`larp-nomesh-patch`** and a series of RDNA 1-specific compiler, GPU runtime, VRAM compaction, Async Compute, and upscaling optimizations (`rdna1/v2-fast` up through `v14.3-xess-sanitize`).

> **Disclaimer:** **This repository contains no game files, code, or assets.** You need your own copy of the game. This project is not affiliated with or endorsed by the game's developer or publisher.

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

1. Build `larp.exe` from source (see [Building from Source](#building-from-source)) and place it inside your `Larp\bin\` folder alongside the required redistributable runtimes (`D3D12\`, `fsr\`, `xess\`, `shader-replace\`).
2. Copy [`tools/rdna1/user.rdna1.example.env`](tools/rdna1/user.rdna1.example.env) to `Larp\user.env` (or use the interactive launcher [`tools/rdna1/Larp-Navi-Launcher.cmd`](tools/rdna1/Larp-Navi-Launcher.cmd)).
3. Run `configure.cmd` once to point to your own unpacked game directory, then launch using the selector or `series-s.cmd`.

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
