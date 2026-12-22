# Instala a versão 0.0.1, publica a 0.0.2 num servidor local e pede ao aplicativo que se atualize.
. "$PSScriptRoot/comum.ps1"
$srv = Join-Path $env:RUNNER_TEMP 'servidor'; New-Item -ItemType Directory -Force $srv | Out-Null
$chave = Join-Path $env:RUNNER_TEMP 'teste.key'
Push-Location apps/desktop
npx tauri signer generate --ci -p '' -w $chave | Out-Null
$env:TAURI_SIGNING_PRIVATE_KEY = Get-Content $chave -Raw
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ''
foreach ($v in '0.0.1', '0.0.2') {
  @{ version = $v; bundle = @{ targets = @('nsis') }; plugins = @{ updater = @{
      pubkey = (Get-Content "$chave.pub" -Raw).Trim(); dangerousInsecureTransportProtocol = $true
      endpoints = @('http://localhost:8099/latest.json') } } } | ConvertTo-Json -Depth 6 | Set-Content teste.json
  npx tauri build --ci --config teste.json
  if ($LASTEXITCODE) { throw "compilação $v" }
}
Pop-Location
$dir = 'target/release/bundle/nsis'
$v1 = Get-ChildItem "$dir/*0.0.1*-setup.exe"; $v2 = Get-ChildItem "$dir/*0.0.2*-setup.exe"
Copy-Item $v2 "$srv/v2.exe"
$ruim = [IO.File]::ReadAllBytes($v2.FullName); $ruim[$ruim.Length - 100] = $ruim[$ruim.Length - 100] -bxor 1
[IO.File]::WriteAllBytes("$srv/ruim.exe", $ruim)
function Publicar($arquivo) {
  @{ version = '0.0.2'; notes = 'teste'; platforms = @{ 'windows-x86_64' = @{
      signature = (Get-Content "$($v2.FullName).sig" -Raw).Trim(); url = "http://localhost:8099/$arquivo" } } } |
    ConvertTo-Json -Depth 5 | Set-Content "$srv/latest.json"
}
$http = Start-Process python "-m http.server 8099 --directory `"$srv`"" -PassThru -WindowStyle Hidden

Start-Process $v1.FullName '/S' -Wait
$exe = Executavel
Exigir ((Entradas).DisplayVersion -eq '0.0.1') 'versão 0.0.1 instalada'
# Cria o banco do usuário e uma marca que a atualização não pode apagar.
$p = Start-Process $exe '--bandeja' -PassThru
Exigir (Esperar 20 { Test-Path "$dados\chico-hub.db" }) 'banco de dados criado'
Start-Sleep 2; Stop-Process $p; Start-Sleep 1
Set-Content "$dados\marca.txt" 'do usuário'
$banco = (Get-Item "$dados\chico-hub.db").CreationTimeUtc

# `-Wait` do PowerShell espera também o que o processo abriu, como o aplicativo já atualizado, e trava a prova.
function Rodar($argumentos) {
  $p = Start-Process $exe $argumentos -PassThru
  $null = $p.Handle
  if (-not $p.WaitForExit(120000)) {
    Copy-Item "$dados\chico-hub.log" $ev -ErrorAction SilentlyContinue
    Get-Content "$dados\chico-hub.log" -Tail 60 -ErrorAction SilentlyContinue | Write-Host
    throw "FALHOU: $argumentos não terminou em 2 minutos"
  }
  $p.ExitCode
}
Publicar 'ruim.exe'
$codigo = Rodar '--atualizar'
Exigir ($codigo -eq 1 -and (Entradas).DisplayVersion -eq '0.0.1') 'pacote adulterado recusado, versão antiga intacta'

Publicar 'v2.exe'
$null = Rodar '--atualizar'
Exigir (Esperar 90 { (Entradas).DisplayVersion -eq '0.0.2' }) 'o aplicativo se atualizou de 0.0.1 para 0.0.2'
Start-Sleep 5
Exigir (@(Entradas).Count -eq 1) 'uma única instalação, na mesma pasta'
Exigir ((Executavel) -eq $exe) 'pasta de instalação mantida'
Exigir ((Get-Item $exe).VersionInfo.ProductVersion -like '0.0.2*') 'executável é o novo'
Exigir ((Get-Content "$dados\marca.txt") -eq 'do usuário' -and (Get-Item "$dados\chico-hub.db").CreationTimeUtc -eq $banco) 'dados do usuário preservados'
Copy-Item "$dados\chico-hub.log" $ev -ErrorAction SilentlyContinue
Stop-Process $http -ErrorAction SilentlyContinue
