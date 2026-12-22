# Cria a versão no GitHub com o instalador, o MSI e o latest.json que os aplicativos instalados consultam.
$ErrorActionPreference = 'Stop'
$tag = "v$env:VERSION"
gh release view $tag 2>$null | Out-Null
if ($LASTEXITCODE -eq 0) { Write-Host "$tag já publicada; mude a versão no Cargo.toml para lançar outra."; exit 0 }
$nsis = Get-ChildItem pacote -Recurse -Filter *-setup.exe
$msi = Get-ChildItem pacote -Recurse -Filter *.msi
$base = "https://github.com/$env:GITHUB_REPOSITORY/releases/download/$tag"
# O GitHub troca espaços por pontos nos nomes; assim o endereço é o mesmo antes e depois do envio.
$n = "CHICO-HUB_$($env:VERSION)_x64-setup.exe"; $m = "CHICO-HUB_$($env:VERSION)_x64.msi"
Copy-Item $nsis $n; Copy-Item $msi $m
$sig = { param($f) (Get-Content "$($f.FullName).sig" -Raw).Trim() }
$notas = if (Test-Path "docs/versoes/$env:VERSION.md") { Get-Content "docs/versoes/$env:VERSION.md" -Raw } else { "CHICO HUB $env:VERSION" }
@{ version = $env:VERSION; notes = $notas; pub_date = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  platforms = @{
    'windows-x86_64' = @{ signature = (& $sig $nsis); url = "$base/$n" }
    'windows-x86_64-nsis' = @{ signature = (& $sig $nsis); url = "$base/$n" }
    'windows-x86_64-msi' = @{ signature = (& $sig $msi); url = "$base/$m" }
  } } | ConvertTo-Json -Depth 5 | Set-Content latest.json
$notas | Set-Content notas.md
gh release create $tag $n $m latest.json --title "CHICO HUB $env:VERSION" --notes-file notas.md --target $env:GITHUB_SHA
if ($LASTEXITCODE) { exit $LASTEXITCODE }
