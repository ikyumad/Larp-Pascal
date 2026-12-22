@echo off
setlocal EnableExtensions EnableDelayedExpansion
title GTA VI - Larp RDNA1 v16 (VRAM Recovery + MeshEmu Turbo + Native FP16)

cls
echo =======================================================================
echo   GTA VI - Larp RDNA1 v16 (VRAM Recovery + MeshEmu Turbo + Native FP16)
echo =======================================================================
echo.
echo   PASSO 1/3 - Escolha o PRESET GRAFICO / CONSOLE (tecle 1 a 3):
echo.
echo   [1] RDNA1 Otimizado       (Xbox Series S + settings.ini otimizado)
echo   [2] Xbox Series S NATIVO  (Preset original Series S, SEM cortes)
echo   [3] Xbox Series X NATIVO  (Preset original Series X, SEM cortes)
echo.
choice /c 123 /n /m "Preset [1-3]: "
set "PRESET_ERR=!errorlevel!"

if "!PRESET_ERR!"=="1" (
    set "PRESET_MODE=rdna1"
    set "PRESET_LABEL=RDNA1 Otimizado - Series S"
    set "CONSOLE_ARG=-SeriesS"
)
if "!PRESET_ERR!"=="2" (
    set "PRESET_MODE=stock_s"
    set "PRESET_LABEL=Xbox Series S NATIVO - Sem cortes"
    set "CONSOLE_ARG=-SeriesS"
)
if "!PRESET_ERR!"=="3" (
    set "PRESET_MODE=stock_x"
    set "PRESET_LABEL=Xbox Series X NATIVO - Sem cortes"
    set "CONSOLE_ARG="
)

echo.
echo   Preset escolhido: !PRESET_LABEL!
echo.
echo   PASSO 2/3 - Escolha o UPSCALER / QUALIDADE (tecle 1 a 8):
echo.
echo   [1] XeSS Ultra Performance  (33%%  -  640x368 interno - Maximo FPS)
echo   [2] XeSS Performance        (50%%  -  960x544 interno - Equilibrio)
echo   [3] XeSS Balanceado         (58%%  - 1120x624 interno)
echo   [4] XeSS Qualidade          (67%%  - 1280x720 interno)
echo   [5] XeSS Ultra Qualidade    (77%%  - 1472x832 interno)
echo   [6] XeSS Nativo (Native AA) (100%% - 1920x1080 interno - Com Sanitizer HDR)
echo   [7] Upscaler Nativo Console (TAAU original - sem XeSS / sem FG)
echo   [8] AMD FSR 3.1 Native AA   (100%% - 1920x1080 - ~2.5ms mais rapido + FG!)
echo.
choice /c 12345678 /n /m "Upscaler [1-8]: "
set "XESS_ERR=!errorlevel!"

set "UPSCALER_ENGINE=xess"
if "!XESS_ERR!"=="1" (
    set "XESS_MODE=ultra performance"
    set "XESS_LABEL=XeSS Ultra Performance - 33%%"
)
if "!XESS_ERR!"=="2" (
    set "XESS_MODE=performance"
    set "XESS_LABEL=XeSS Performance - 50%%"
)
if "!XESS_ERR!"=="3" (
    set "XESS_MODE=balanced"
    set "XESS_LABEL=XeSS Balanceado - 58%%"
)
if "!XESS_ERR!"=="4" (
    set "XESS_MODE=quality"
    set "XESS_LABEL=XeSS Qualidade - 67%%"
)
if "!XESS_ERR!"=="5" (
    set "XESS_MODE=ultra quality"
    set "XESS_LABEL=XeSS Ultra Qualidade - 77%%"
)
if "!XESS_ERR!"=="6" (
    set "XESS_MODE=native"
    set "XESS_LABEL=XeSS Native AA - 100%%"
)
if "!XESS_ERR!"=="7" (
    set "UPSCALER_ENGINE=off"
    set "XESS_MODE=default"
    set "XESS_LABEL=TAAU Nativo do Console - sem FG"
)
if "!XESS_ERR!"=="8" (
    set "UPSCALER_ENGINE=fsr"
    set "XESS_MODE=native"
    set "XESS_LABEL=AMD FSR 3.1 Native AA - 100%%"
)

echo.
echo   Upscaler escolhido: !XESS_LABEL!
echo.

set "FG_GEN=off"
set "FG_MULT=off"
set "XESS_FG_NUM="
set "FG_LABEL=Desligado - FPS nativo"

if "!UPSCALER_ENGINE!"=="off" goto :SKIP_FG

echo   PASSO 3/3 - Escolha o FRAME GENERATION (tecle 0 a 7):
echo.
echo   [0] Desligado          (FPS nativo, menor latencia)
echo   [1] Intel XeSS-FG 2x   + XeLL (mais estavel / melhor qualidade)
echo   [2] Intel XeSS-FG 3x   + XeLL (pede 3x; SDK Intel pode limitar a 2x em AMD)
echo   [3] Intel XeSS-FG 4x   + XeLL (pede 4x; SDK Intel pode limitar a 2x em AMD)
echo   [4] MVFG 3x            (Multi-Frame 3x REAL na RX 5500 XT)
echo   [5] MVFG 4x            (Multi-Frame 4x REAL na RX 5500 XT)
echo   [6] MVFG 6x            (Multi-Frame 6x REAL na RX 5500 XT)
echo   [7] AMD FSR 3.1 FG 2x  (Frame Gen nativo AMD - mais leve na RDNA1)
echo.
choice /c 01234567 /n /m "Frame Gen [0-7]: "
set "FG_ERR=!errorlevel!"

if "!FG_ERR!"=="1" (
    set "FG_GEN=off"
    set "FG_MULT=off"
    set "XESS_FG_NUM="
    set "FG_LABEL=Desligado - FPS nativo"
)
if "!FG_ERR!"=="2" (
    set "FG_GEN=xess"
    set "FG_MULT=2x"
    set "XESS_FG_NUM=2"
    set "FG_LABEL=Intel XeSS-FG 2x + XeLL"
)
if "!FG_ERR!"=="3" (
    set "FG_GEN=xess"
    set "FG_MULT=3x"
    set "XESS_FG_NUM=3"
    set "FG_LABEL=Intel XeSS-FG 3x + XeLL"
)
if "!FG_ERR!"=="4" (
    set "FG_GEN=xess"
    set "FG_MULT=4x"
    set "XESS_FG_NUM=4"
    set "FG_LABEL=Intel XeSS-FG 4x + XeLL"
)
if "!FG_ERR!"=="5" (
    set "FG_GEN=mvfg"
    set "FG_MULT=3x"
    set "XESS_FG_NUM="
    set "FG_LABEL=MVFG 3x real"
)
if "!FG_ERR!"=="6" (
    set "FG_GEN=mvfg"
    set "FG_MULT=4x"
    set "XESS_FG_NUM="
    set "FG_LABEL=MVFG 4x real"
)
if "!FG_ERR!"=="7" (
    set "FG_GEN=mvfg"
    set "FG_MULT=6x"
    set "XESS_FG_NUM="
    set "FG_LABEL=MVFG 6x real"
)
if "!FG_ERR!"=="8" (
    set "FG_GEN=fsr"
    set "FG_MULT=2x"
    set "XESS_FG_NUM="
    set "FG_LABEL=AMD FSR 3.1 FG 2x"
)
goto :AFTER_FG

:SKIP_FG
echo   Nota: TAAU nativo do console nao usa Frame Generation. FG definido como Desligado.

:AFTER_FG
REM --- Gerencia settings.ini de forma segura (nunca toca nos saves!) ---
set "DATA_DIR=%~dp0data\7952987A"
set "CUR_INI=!DATA_DIR!\settings.ini"
set "RDNA1_INI=!DATA_DIR!\settings.rdna1.ini"
set "MODE_FILE=!DATA_DIR!\settings.mode"
set "PREV_MODE=rdna1"
if exist "!MODE_FILE!" (
    set /p PREV_MODE=<"!MODE_FILE!"
)

if "!PRESET_MODE!"=="rdna1" goto :SET_INI_RDNA1

if /i not "!PREV_MODE!"=="stock" (
    if exist "!CUR_INI!" copy /y "!CUR_INI!" "!RDNA1_INI!" >nul
)
> "!CUR_INI!" echo ; Preset NATIVO do console - todas as opcoes graficas no padrao original
> "!MODE_FILE!" echo stock
goto :WRITE_ENV

:SET_INI_RDNA1
if /i "!PREV_MODE!"=="stock" (
    if exist "!RDNA1_INI!" copy /y "!RDNA1_INI!" "!CUR_INI!" >nul
) else (
    if exist "!CUR_INI!" copy /y "!CUR_INI!" "!RDNA1_INI!" >nul
)
> "!MODE_FILE!" echo rdna1

:WRITE_ENV
set "OUT=%~dp0user.env"
> "%OUT%" echo # Gerado automaticamente pelo seletor RDNA1 v16
>> "%OUT%" echo # Preset: !PRESET_LABEL! ^| Upscaler: !XESS_LABEL! ^| FG: !FG_LABEL!
>> "%OUT%" echo LARP_PIPELINE_NO_HOLD=1
>> "%OUT%" echo LARP_PIPELINE_WAIT_MS=4
>> "%OUT%" echo LARP_PRELOAD_THREADS=6
>> "%OUT%" echo LARP_LASTING_LIVE_WAIT_MS=16
>> "%OUT%" echo LARP_CULL_FIRST=1
>> "%OUT%" echo LARP_MESH_FAST=1
>> "%OUT%" echo LARP_MESH_FAST_AMD=1
>> "%OUT%" echo LARP_MESH_EMU_SYNC=precise
>> "%OUT%" echo LARP_MESH_EMU_MB=4
>> "%OUT%" echo LARP_MESH_COMPACT_MB=4
>> "%OUT%" echo LARP_MESH_EMU_RING=40
>> "%OUT%" echo LARP_MESH_ROOT_DELTA=1
>> "%OUT%" echo LARP_OPT_SKIP_UNTOUCHED_LISTS=0
>> "%OUT%" echo LARP_EMPTY_WALKS=1
>> "%OUT%" echo LARP_SKIP_NORT_PROBES=0
>> "%OUT%" echo LARP_SKIP_PIPELINES=
>> "%OUT%" echo LARP_AMBIENT_HYBRID=0
>> "%OUT%" echo LARP_AMBIENT_SHADE=0
>> "%OUT%" echo LARP_AMBIENT_CHROMA_SCRUB=1
>> "%OUT%" echo LARP_PAGER_BACKOFF=1
>> "%OUT%" echo LARP_SUBRENDER_WORKERS=5
>> "%OUT%" echo LARP_ASYNC_COMPUTE=1
>> "%OUT%" echo LARP_BARRIER_MERGE=1
>> "%OUT%" echo LARP_SHADOW_SLABS=1
>> "%OUT%" echo LARP_COMPACT_TEXTURES=1
>> "%OUT%" echo LARP_SHED_DXIL=1
>> "%OUT%" echo LARP_STREAM_NATIVE_POOL=1
>> "%OUT%" echo LARP_RDNA_FLOAT=1
>> "%OUT%" echo LARP_F16_HW_CVT=1
>> "%OUT%" echo LARP_NATIVE_F16=1
>> "%OUT%" echo LARP_COHERENT_VIEWS=smart
>> "%OUT%" echo LARP_XESS_SANITIZE=1
>> "%OUT%" echo LARP_CARD_TIMES=0
if "!PRESET_MODE!"=="rdna1" (
    >> "%OUT%" echo LARP_SKIP_SHADOW_MESH=keep=3
    >> "%OUT%" echo LARP_SKIP_SHADOW_VS=keep=3
    >> "%OUT%" echo LARP_DYN_LOD=22,28,0.50,0.75
    >> "%OUT%" echo LARP_MIP_BIAS=auto-soft
    >> "%OUT%" echo LARP_CROWD_DENSITY=0.15
    >> "%OUT%" echo LARP_TRAFFIC_DENSITY=0.20
)
>> "%OUT%" echo LARP_RESOLUTION=1920x1080
if /i "!UPSCALER_ENGINE!"=="off" (
    >> "%OUT%" echo LARP_UPSCALER=off
) else (
    >> "%OUT%" echo LARP_UPSCALER=!UPSCALER_ENGINE!
    >> "%OUT%" echo LARP_UPSCALER_SCALE=!XESS_MODE!
)
if /i "!FG_GEN!"=="xess" (
    >> "%OUT%" echo LARP_FRAME_GENERATOR=xess
    >> "%OUT%" echo LARP_FRAME_GENERATION=!FG_MULT!
    >> "%OUT%" echo LARP_XESS_FG=!XESS_FG_NUM!
)
if /i "!FG_GEN!"=="fsr" (
    >> "%OUT%" echo LARP_FRAME_GENERATOR=fsr
    >> "%OUT%" echo LARP_FRAME_GENERATION=!FG_MULT!
    >> "%OUT%" echo LARP_XESS_FG=
)
if /i "!FG_GEN!"=="mvfg" (
    >> "%OUT%" echo LARP_FRAME_GENERATOR=mvfg
    >> "%OUT%" echo LARP_FRAME_GENERATION=!FG_MULT!
    >> "%OUT%" echo LARP_XESS_FG=
)
if /i "!FG_GEN!"=="off" (
    >> "%OUT%" echo LARP_FRAME_GENERATION=off
    >> "%OUT%" echo LARP_XESS_FG=
)
>> "%OUT%" echo LARP_FRAME_RATE=

if /i "%~1"=="--dry-run" (
    echo [dry-run] Preset=!PRESET_MODE! ConsoleArg=!CONSOLE_ARG! Upscaler=!XESS_LABEL! FG=!FG_LABEL!
    exit /b 0
)

echo.
echo =======================================================================
echo   Iniciando GTA VI:
echo   - Preset:   !PRESET_LABEL!
echo   - Upscaler: !XESS_LABEL!
echo   - FrameGen: !FG_LABEL!
echo =======================================================================
echo.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0bin\launch.ps1" !CONSOLE_ARG! %*
pause
