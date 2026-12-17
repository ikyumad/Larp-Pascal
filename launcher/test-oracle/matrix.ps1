# Compares "Larp-Navi Seletor.exe --dry-run" with the text-mode selector .cmd beside this script (the oracle),
# for every combination the .cmd accepts (171) in 6 starting states of data\7952987A, also with --sem-mouse.
# Runs only in scratch folders under -Work; never starts the game.
#
#   powershell -NoProfile -ExecutionPolicy Bypass -File matrix.ps1 -Seletor "<pkg>\Larp-Navi Seletor.exe" -Work <empty dir> -Out result.csv
#   -SeedData <dir with settings.ini and settings.rdna1.ini>: use those (copies) instead of the built-in sample files.
#   -ExtraStates: also run 2/8/1-style rows (upscaler 8, FG 1) in each preset x state (+18 rows).
# Pass: every column *_ok / dryrun_igual true and every exit code 0 (env_ok: only line 1, the comment, differs).
param([Parameter(Mandatory)][string]$Seletor, [Parameter(Mandatory)][string]$Work, [Parameter(Mandatory)][string]$Out,
      [string]$Oracle,
      [string]$SeedData, [switch]$ExtraStates)
$ErrorActionPreference = 'Stop'
if (-not $Oracle) { $Oracle = Join-Path $PSScriptRoot 'Jogar - RDNA1 v8 XeSS (Escolher Qualidade).cmd' }
$cmdName = Split-Path -Leaf $Oracle
$enc = [Text.Encoding]::ASCII
if ($SeedData) {
  $liveIni = [IO.File]::ReadAllBytes((Join-Path $SeedData 'settings.ini'))
  $liveRdna1 = [IO.File]::ReadAllBytes((Join-Path $SeedData 'settings.rdna1.ini'))
} else {
  $liveIni = $enc.GetBytes("; Preset NATIVO do console - todas as opcoes graficas no padrao original`r`n")
  $liveRdna1 = $enc.GetBytes("; sample rdna1 settings`r`nresolution = 1920x1080`r`ntexture_detail = 0`r`n")
}
$other = $enc.GetBytes("; custom settings X`r`nfoo = 1`r`n")
$marked = $liveRdna1 + $enc.GetBytes("; marker cur`r`n")
$states = @(
  @{ n='S1 stock';            ini=$liveIni; mode='stock';  rdna1=$liveRdna1 },
  @{ n='S2 rdna1';            ini=$marked;  mode='rdna1';  rdna1=$other },
  @{ n='S3 sem-mode';         ini=$other;   mode=$null;    rdna1=$liveRdna1 },
  @{ n='S4 stock-sem-rdna1ini'; ini=$liveIni; mode='stock'; rdna1=$null },
  @{ n='S5 rdna1-sem-ini';    ini=$null;    mode='rdna1';  rdna1=$liveRdna1 },
  @{ n='S6 STOCK-maiusc';     ini=$liveIni; mode='STOCK';  rdna1=$other }
)
function Seed($dir, $s) {
  New-Item -ItemType Directory -Force $dir | Out-Null
  if ($s.ini) { [IO.File]::WriteAllBytes((Join-Path $dir 'settings.ini'), $s.ini) }
  if ($s.mode) { [IO.File]::WriteAllText((Join-Path $dir 'settings.mode'), $s.mode + "`r`n", $enc) }
  if ($s.rdna1) { [IO.File]::WriteAllBytes((Join-Path $dir 'settings.rdna1.ini'), $s.rdna1) }
  [IO.File]::WriteAllText((Join-Path $dir 'saves-sentinel.txt'), 'nao tocar', $enc)
}
function Run($exe, $argline, $stdin, $cwd) {
  $psi = New-Object Diagnostics.ProcessStartInfo $exe, $argline
  $psi.UseShellExecute = $false; $psi.RedirectStandardOutput = $true; $psi.RedirectStandardError = $true
  $psi.RedirectStandardInput = $true; $psi.WorkingDirectory = $cwd; $psi.CreateNoWindow = $true
  $p = [Diagnostics.Process]::Start($psi)
  if ($stdin) { $p.StandardInput.Write($stdin) }
  $p.StandardInput.Close()
  $o = $p.StandardOutput.ReadToEndAsync(); $e = $p.StandardError.ReadToEndAsync()
  if (-not $p.WaitForExit(60000)) { $p.Kill(); throw "timeout $exe $argline" }
  @{ code = $p.ExitCode; out = $o.Result; err = $e.Result }
}
function Hash8($path) { if (Test-Path $path) { (Get-FileHash $path -Algorithm SHA256).Hash.Substring(0,8) } else { '-' } }
$combos = @()
foreach ($p in 1..3) { foreach ($u in 1..8) { if ($u -eq 7) { $combos += ,@($p,$u,$null) } else { foreach ($f in 0..7) { $combos += ,@($p,$u,$f) } } } }
if ($ExtraStates) { foreach ($p in 1..3) { foreach ($k in 0..5) { $combos += ,@($p,8,1,$k) } } }
$rows = @(); $idx = 0
foreach ($c in $combos) {
  $p,$u,$f = $c[0],$c[1],$c[2]
  $si = if ($c.Count -gt 3) { $c[3] } else { $idx % $states.Count }
  $s = $states[$si]
  $code = if ($null -eq $f) { "$p/$u" } else { "$p/$u/$f" }
  $answers = if ($null -eq $f) { "$p$u" } else { "$p$u$f" }
  $run = Join-Path $Work ("run{0:D3}" -f $idx)
  $a = Join-Path $run 'cmd'; $b = Join-Path $run 'sel'; $c3 = Join-Path $run 'selsm'
  New-Item -ItemType Directory -Force $a, $b, $c3 | Out-Null
  Copy-Item -LiteralPath $Oracle -Destination $a
  Seed (Join-Path $a 'data\7952987A') $s
  Seed (Join-Path $b 'data\7952987A') $s
  Seed (Join-Path $c3 'data\7952987A') $s
  $r1 = Run 'cmd.exe' ('/s /c ""' + (Join-Path $a $cmdName) + '" --dry-run"') $answers $a
  $r2 = Run $Seletor ('--dry-run "' + (Join-Path $b 'user.env') + '" "' + (Join-Path $b 'data\7952987A') + '" --choices ' + $code) $null $b
  $r3 = Run $Seletor ('--dry-run "' + (Join-Path $c3 'user.env') + '" "' + (Join-Path $c3 'data\7952987A') + '" --choices ' + $code + ' --sem-mouse') $null $c3
  $e3 = [IO.File]::ReadAllText((Join-Path $c3 'user.env'), $enc)
  $e2raw = [IO.File]::ReadAllText((Join-Path $b 'user.env'), $enc)
  $smEnvOk = ($e3 -ceq ($e2raw + "LARP_KBM=0`r`n"))
  $smDryOk = ($r3.out.Trim() -ceq ($r2.out.Trim() + ' MouseTeclado=Desligado'))
  $smSetOk = $true
  foreach ($fn in 'settings.ini','settings.mode','settings.rdna1.ini','saves-sentinel.txt') {
    if ((Hash8 (Join-Path $b "data\7952987A\$fn")) -ne (Hash8 (Join-Path $c3 "data\7952987A\$fn"))) { $smSetOk = $false }
  }
  $dl1 = ($r1.out -split "`r?`n" | Where-Object { $_ -like '`[dry-run`]*' }) -join ''
  $dl2 = $r2.out.Trim()
  $e1 = [IO.File]::ReadAllText((Join-Path $a 'user.env'), $enc) -split "`r`n"
  $e2 = [IO.File]::ReadAllText((Join-Path $b 'user.env'), $enc) -split "`r`n"
  $diff = @()
  if ($e1.Count -ne $e2.Count) { $diff += "linhas $($e1.Count)/$($e2.Count)" }
  for ($i = 0; $i -lt [Math]::Max($e1.Count, $e2.Count); $i++) { if ($e1[$i] -cne $e2[$i]) { $diff += ($i + 1) } }
  $envOk = ($diff.Count -eq 1 -and $diff[0] -eq 1 -and $e2[0].StartsWith('# '))
  $setOk = $true; $setDesc = @()
  foreach ($fn in 'settings.ini','settings.mode','settings.rdna1.ini','saves-sentinel.txt') {
    $h1 = Hash8 (Join-Path $a "data\7952987A\$fn"); $h2 = Hash8 (Join-Path $b "data\7952987A\$fn")
    if ($h1 -ne $h2) { $setOk = $false }
    $setDesc += $h1
  }
  $mode = ([IO.File]::ReadAllText((Join-Path $a 'data\7952987A\settings.mode'))).Trim()
  $rows += [pscustomobject]@{ run=$idx; escolha=$code; estado=$s.n; cmd_exit=$r1.code; sel_exit=$r2.code; env_linhas=$e1.Count;
    env_dif_linhas=($diff -join ','); env_ok=$envOk; settings_ok=$setOk; modo_final=$mode; ini=$setDesc[0]; rdna1ini=$setDesc[2];
    dryrun_igual=($dl1 -ceq $dl2); dryrun=$dl1; semmouse_exit=$r3.code; semmouse_env_so_1_linha=$smEnvOk; semmouse_dryrun_ok=$smDryOk; semmouse_settings_ok=$smSetOk }
  $idx++
}
$rows | Export-Csv -NoTypeInformation -Encoding UTF8 $Out
"total=$($rows.Count) env_ok=$(($rows | ? env_ok).Count) settings_ok=$(($rows | ? settings_ok).Count) dryrun_igual=$(($rows | ? dryrun_igual).Count) cmd_exit0=$(($rows | ? { $_.cmd_exit -eq 0 }).Count) sel_exit0=$(($rows | ? { $_.sel_exit -eq 0 }).Count) semmouse_env=$(($rows | ? semmouse_env_so_1_linha).Count) semmouse_dry=$(($rows | ? semmouse_dryrun_ok).Count) semmouse_set=$(($rows | ? semmouse_settings_ok).Count) semmouse_exit0=$(($rows | ? { $_.semmouse_exit -eq 0 }).Count)"
