# Compilar o Larp Pascal

Use um checkout limpo da tag da versão no Windows x64, fora da pasta do jogo.

## Runtime

As versões publicadas usam Rust 1.98.1 `x86_64-pc-windows-gnu` e MinGW-w64 GCC 16.2.0 (UCRT). O ligador precisa receber também `-luuid -ldxguid`.

```powershell
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --locked --release -p larp --target x86_64-pc-windows-gnu
```

Na primeira vez, o build busca e confere os shaders do FidelityFX SDK 2.4.0. Para compilar sem internet, veja `LARP_FFX_DIR` em [patches/README.md](patches/README.md). A toolchain MSVC do Larp-Navi v16.9.1 também deve servir, mas não a testamos aqui.

## Launcher e testes

```powershell
.\launcher\build.cmd
cargo test --locked -p larp-gpu -p larp-shader -p larp-hle
```

## Pacote

`tools\release\empacotar.ps1` monta o ZIP. Os binários de terceiros não ficam neste repositório: eles vêm do pacote do [Larp-Navi v16.9.1](https://github.com/kazin1898/Larp-Navi/releases/tag/v16.9.1), e cada um é conferido contra `pacote\base.sha256`. O passo a passo está em [docs/releases.md](docs/releases.md).
