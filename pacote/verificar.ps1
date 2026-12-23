# Confere os arquivos do pacote contra o SHA256SUMS.txt que veio junto. Nao muda nada.
$ErrorActionPreference = 'Stop'
$raiz = Split-Path -Parent $PSScriptRoot
$lista = Get-Content -LiteralPath (Join-Path $raiz 'SHA256SUMS.txt') -Encoding UTF8 | Where-Object { $_.Trim() }
$ruins = 0
foreach ($linha in $lista) {
    $hash, $rel = $linha -split '  ', 2
    $arq = Join-Path $raiz $rel
    if (-not (Test-Path -LiteralPath $arq -PathType Leaf)) { Write-Host "FALTA      $rel" -ForegroundColor Red; $ruins++; continue }
    if ((Get-FileHash -LiteralPath $arq -Algorithm SHA256).Hash -ne $hash) { Write-Host "DIFERENTE  $rel" -ForegroundColor Red; $ruins++ }
}
if ($ruins) { Write-Host "$ruins de $($lista.Count) arquivos com problema. Baixe e extraia o zip de novo." -ForegroundColor Red; exit 1 }
Write-Host "Tudo certo: $($lista.Count) arquivos conferidos." -ForegroundColor Green
