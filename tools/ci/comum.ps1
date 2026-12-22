$ErrorActionPreference = 'Stop'
$ev = Join-Path $PWD 'evidencias'
New-Item -ItemType Directory -Force $ev | Out-Null
$dados = Join-Path $env:LOCALAPPDATA 'br.chicohub.desktop'

function Entradas {
  Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' -ErrorAction SilentlyContinue |
    Where-Object { $_.DisplayName -eq 'CHICO HUB' }
}
function Exigir($cond, $texto) {
  if (-not $cond) { throw "FALHOU: $texto" }
  $linha = "ok: $texto"; Write-Host $linha; Add-Content (Join-Path $ev 'resultado.txt') $linha
}
function Executavel {
  $p = (Entradas | Select-Object -First 1).InstallLocation.Trim('"')
  Join-Path $p 'chico-hub.exe'
}
function Esperar($segundos, $bloco) {
  for ($i = 0; $i -lt $segundos * 2; $i++) { if (& $bloco) { return $true }; Start-Sleep -Milliseconds 500 }
  $false
}
