$ErrorActionPreference = 'Stop'

$target = 'x86_64-pc-windows-msvc'
cargo build --release --locked --target $target --manifest-path (Join-Path $PSScriptRoot 'Cargo.toml')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$bundle = Join-Path $PSScriptRoot 'pendu-4d.bundle\Contents'
$demo = Join-Path $PSScriptRoot 'demo\Plugins\pendu-4d.bundle\Contents'
foreach ($directory in @($bundle, $demo)) {
    $binary = Join-Path $directory 'Windows64'
    $resources = Join-Path $directory 'Resources'
    New-Item -ItemType Directory -Force $binary, $resources | Out-Null
    Copy-Item (Join-Path $PSScriptRoot "target\$target\release\pendu_4d.dll") (Join-Path $binary 'pendu-4d.4DX') -Force
    Copy-Item (Join-Path $PSScriptRoot 'resources\manifest.json') (Join-Path $resources 'manifest.json') -Force
}
Write-Output "Plugin construit : $bundle"
Write-Output "Plugin installe pour la demonstration : $demo"
