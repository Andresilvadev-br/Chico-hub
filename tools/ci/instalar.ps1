. "$PSScriptRoot/comum.ps1"
$setup = Get-ChildItem target/release/bundle/nsis/*-setup.exe | Select-Object -First 1
$msi = Get-ChildItem target/release/bundle/msi/*.msi | Select-Object -First 1
Exigir $setup "instalador NSIS gerado ($($setup.Name), $([math]::Round($setup.Length/1MB,1)) MB)"
Exigir $msi "instalador MSI gerado ($($msi.Name), $([math]::Round($msi.Length/1MB,1)) MB)"

$p = Start-Process $setup.FullName '/S' -Wait -PassThru
Exigir ($p.ExitCode -eq 0) 'instalação silenciosa sem administrador'
$exe = Executavel
Exigir (Test-Path $exe) "executável instalado"
$b = [IO.File]::ReadAllBytes($exe); $pe = [BitConverter]::ToInt32($b, 0x3C)
Exigir ([BitConverter]::ToUInt16($b, $pe + 4) -eq 0x8664) 'executável x64'

$json = Join-Path $ev 'autoteste.json'
$p = Start-Process $exe "--autoteste `"$json`"" -Wait -PassThru
$t = Get-Content $json -Raw | ConvertFrom-Json
foreach ($n in 'devices.refresh', 'drivers.list', 'audio.state', 'battery.overview', 'compat.report', 'compat.catalog', 'settings.get') {
  if ($n -eq 'audio.state' -and -not $t.$n.ok) { Write-Host "::warning::áudio: $($t.$n.error)"; continue }
  Exigir $t.$n.ok "$n respondeu em $($t.$n.ms) ms $($t.$n.error)"
}
Exigir ($t.nodes -gt 0) "SetupAPI leu $($t.nodes) nós PnP"
Exigir ($t.apps -gt 0) "programas instalados lidos: $($t.apps)"
Exigir ($t.signature.trusted -and $t.signature.signer -match 'Microsoft') "Authenticode aceitou explorer.exe ($($t.signature.signer))"
Exigir (-not $t.unsigned.trusted) 'Authenticode recusou um executável sem assinatura'
Exigir $t.raw_input 'Raw Input registrado e liberado'

node tools/ci/nativo.mjs $exe $ev
if ($LASTEXITCODE) { throw 'FALHOU: janela nativa' }

# Bandeja: sem janela, sem WebView, consumo em repouso.
$p = Start-Process $exe '--bandeja' -PassThru
Start-Sleep 12
$p.Refresh(); $c0 = $p.TotalProcessorTime.TotalMilliseconds
Start-Sleep 20
$p.Refresh()
$cpu = [math]::Round(($p.TotalProcessorTime.TotalMilliseconds - $c0) / 20000 * 100, 2)
$mb = [math]::Round($p.WorkingSet64 / 1MB, 1)
Exigir (-not $p.HasExited) "na bandeja: $mb MB de memória e $cpu% de um núcleo em 20 s"
Exigir ($mb -lt 100) 'menos de 100 MB na bandeja'
Stop-Process $p; Start-Sleep 1

$un = (Entradas | Select-Object -First 1).UninstallString.Trim('"')
$p = Start-Process $un '/S' -Wait -PassThru
Exigir (Esperar 30 { -not (Test-Path $exe) }) 'desinstalação removeu o executável'
Exigir (-not (Entradas)) 'desinstalação removeu o registro'

$p = Start-Process msiexec "/i `"$($msi.FullName)`" /qn /l*v `"$ev\msi.log`"" -Wait -PassThru
Exigir ($p.ExitCode -eq 0) 'MSI instalado'
$p = Start-Process msiexec "/x `"$($msi.FullName)`" /qn" -Wait -PassThru
Exigir ($p.ExitCode -eq 0) 'MSI desinstalado'
