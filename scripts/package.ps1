# Compila IMAGO en modo release y arma dist/IMAGO-<versión>-win64.zip
# Uso:  powershell -ExecutionPolicy Bypass -File scripts/package.ps1
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
cargo build --release -p imago-app -p imago-cli
if ($LASTEXITCODE -ne 0) { throw 'cargo build falló' }

$name = "IMAGO-$version-win64"
$stage = Join-Path $root "dist\$name"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item target\release\imago-studio.exe (Join-Path $stage 'IMAGO.exe')
Copy-Item target\release\imago.exe (Join-Path $stage 'imago-cli.exe')  # IMAGO.exe e imago.exe chocarían en Windows
Copy-Item README.md $stage
New-Item -ItemType Directory -Force (Join-Path $stage 'licencias') | Out-Null
Copy-Item assets\fonts\OFL.txt (Join-Path $stage 'licencias\JetBrainsMono-OFL.txt')
Copy-Item assets\fonts\Inter-OFL.txt (Join-Path $stage 'licencias\Inter-OFL.txt')
Copy-Item assets\fonts\SourceSerif4-OFL.txt (Join-Path $stage 'licencias\SourceSerif4-OFL.txt')

$zip = Join-Path $root "dist\$name.zip"
if (Test-Path $zip) { Remove-Item -Force $zip }
Compress-Archive -Path $stage -DestinationPath $zip
Write-Host "paquete -> $zip"
