# Monta o zip unico do Larp Pascal, o SHA256SUMS.txt e as notas da release.
#   -Versao v1.0-beta1  -Exe <larp.exe>  -Base <pacote base>  -Strip <strip.exe>  [-Saida dist]
# A base sao os arquivos de terceiros e scripts do pacote do Larp-Navi; cada um e conferido contra pacote\base.sha256.
param(
    [Parameter(Mandatory)][ValidatePattern('^v\d+\.\d+(\.\d+)?(-[a-z0-9]+)?$')][string]$Versao,
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$Base,
    [Parameter(Mandatory)][string]$Strip,
    [string]$Saida
)
$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$pacote = Join-Path $repo 'pacote'
if (-not $Saida) { $Saida = Join-Path $repo 'dist' }
$nome = "Larp-Pascal-$Versao-GTX10"
$notas = Join-Path $pacote "notas\$Versao.md"
if (-not (Test-Path -LiteralPath $notas)) { throw "faltam as notas da versao: $notas" }
$dir = Join-Path $Saida $nome
$zip = "$dir.zip"
if ((Test-Path -LiteralPath $dir) -or (Test-Path -LiteralPath $zip)) { throw "ja existe ${dir}: use outra versao ou apague" }
$utf8 = New-Object Text.UTF8Encoding($false)
function Get-Sha([string]$p) { (Get-FileHash -LiteralPath $p -Algorithm SHA256).Hash.ToLowerInvariant() }
New-Item -ItemType Directory -Force $dir | Out-Null

# 1. Base: so o que esta na lista, e so se for identico.
foreach ($linha in Get-Content -LiteralPath (Join-Path $pacote 'base.sha256') -Encoding UTF8) {
    if (-not $linha.Trim()) { continue }
    $hash, $rel = $linha -split '  ', 2
    $de = Join-Path $Base $rel
    if (-not (Test-Path -LiteralPath $de)) { throw "falta na base: $rel" }
    if ((Get-Sha $de) -ne $hash) { throw "arquivo da base diferente do original: $rel" }
    $para = Join-Path $dir $rel
    New-Item -ItemType Directory -Force (Split-Path -Parent $para) | Out-Null
    Copy-Item -LiteralPath $de -Destination $para
}

# 2. O que e do Larp Pascal.
& $Strip -o (Join-Path $dir 'bin\larp.exe') $Exe
if ($LASTEXITCODE) { throw 'strip falhou' }
$fontes = Join-Path $dir 'launcher-src'
New-Item -ItemType Directory -Force $fontes | Out-Null
Copy-Item -Path (Join-Path $repo 'launcher\*') -Destination $fontes
& cmd /c "`"$fontes\build.cmd`"" | Out-Host
if (-not (Test-Path -LiteralPath (Join-Path $dir 'Larp Pascal.exe'))) { throw 'o launcher nao compilou' }
Copy-Item -LiteralPath (Join-Path $repo 'launcher\launch-medir.ps1'), (Join-Path $pacote 'verificar.ps1') -Destination (Join-Path $dir 'bin')
Copy-Item -Path (Join-Path $pacote 'licenses\*') -Destination (Join-Path $dir 'licenses')
Copy-Item -LiteralPath (Join-Path $pacote 'Verificar arquivos.cmd') -Destination $dir
$commit = (& git -C $repo rev-parse HEAD).Trim()
if (& git -C $repo status --porcelain) { throw 'ha mudancas sem commit: o pacote precisa bater com o codigo publicado' }
$troca = @{ '{{VERSAO}}' = $Versao; '{{ZIP}}' = "$nome.zip"; '{{COMMIT}}' = $commit
    '{{SHA_LARP}}' = Get-Sha (Join-Path $dir 'bin\larp.exe'); '{{SHA_LAUNCHER}}' = Get-Sha (Join-Path $dir 'Larp Pascal.exe') }
function Expand-Texto([string]$p) { $t = [IO.File]::ReadAllText($p); foreach ($k in $troca.Keys) { $t = $t.Replace($k, $troca[$k]) }; $t }
foreach ($txt in 'LEIA-ME.txt', 'README.txt', 'BUILD.txt', 'THIRD-PARTY-NOTICES.txt', 'CREDITS.txt') {
    $t = (Expand-Texto (Join-Path $pacote $txt)) -replace "`r?`n", "`r`n"
    [IO.File]::WriteAllText((Join-Path $dir $txt), $t, (New-Object Text.UTF8Encoding($true)))
}

# 3. Nada pessoal nem do jogo pode ir junto.
$proibidos = 'user.env', 'user.ps1', 'game-dir.txt', 'Larp Pascal.ini', 'settings.ini'
$arquivos = Get-ChildItem -LiteralPath $dir -Recurse -File
$ruins = $arquivos | Where-Object { $_.Name -in $proibidos -or $_.FullName.Substring($dir.Length) -match '^\\(cache|data|logs)\\' -or $_.Extension -in '.rpf', '.pdb', '.log', '.bak' -or $_.Name -like 'game_*' }
if ($ruins) { throw "arquivo pessoal ou do jogo no pacote: $($ruins.Name -join ', ')" }
$latin = [Text.Encoding]::GetEncoding(28591)
foreach ($f in $arquivos) {
    $b = [IO.File]::ReadAllBytes($f.FullName); $t = $latin.GetString($b)
    foreach ($s in "\Users\$env:USERNAME", "/Users/$env:USERNAME", "/c/Users/$env:USERNAME") {
        foreach ($forma in $s, $latin.GetString([Text.Encoding]::Unicode.GetBytes($s))) {
            if ($t.IndexOf($forma, [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw "caminho pessoal dentro de $($f.Name)" }
        }
    }
}

# 4. Lista SHA-256 de dentro do pacote (usada por "Verificar arquivos.cmd").
$linhas = $arquivos | Sort-Object FullName | ForEach-Object { "$(Get-Sha $_.FullName)  $($_.FullName.Substring($dir.Length + 1).Replace('\', '/'))" }
[IO.File]::WriteAllText((Join-Path $dir 'SHA256SUMS.txt'), ($linhas -join "`n") + "`n", $utf8)

# 5. Zip com uma pasta so dentro, o SHA256SUMS.txt da release e as notas prontas.
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$z = [IO.Compression.ZipFile]::Open($zip, 'Create')
try {
    foreach ($f in Get-ChildItem -LiteralPath $dir -Recurse -File) {
        $rel = "$nome/" + $f.FullName.Substring($dir.Length + 1).Replace('\', '/')
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($z, $f.FullName, $rel, 'Optimal')
    }
} finally { $z.Dispose() }
$shaZip = Get-Sha $zip
[IO.File]::WriteAllText((Join-Path $Saida 'SHA256SUMS.txt'), "$shaZip  $nome.zip`n$($troca['{{SHA_LARP}}'])  bin/larp.exe`n$($troca['{{SHA_LAUNCHER}}'])  Larp Pascal.exe`n", $utf8)
$troca['{{SHA_ZIP}}'] = $shaZip; $troca['{{BYTES}}'] = "$((Get-Item -LiteralPath $zip).Length)"
[IO.File]::WriteAllText((Join-Path $Saida "notas-$Versao.md"), (Expand-Texto $notas), $utf8)
Write-Host "pronto: $zip"
Get-Content (Join-Path $Saida 'SHA256SUMS.txt')
