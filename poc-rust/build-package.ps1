$ErrorActionPreference = 'Stop'

$target = 'x86_64-pc-windows-msvc'
$manifest = Join-Path $PSScriptRoot 'Cargo.toml'
cargo build --release --target $target --manifest-path $manifest
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$contents = Join-Path $PSScriptRoot 'nouveau-plugin-rust.bundle\Contents'
$binaryDirectory = Join-Path $contents 'Windows64'
$resourceDirectory = Join-Path $contents 'Resources'
$releaseDirectory = Join-Path $PSScriptRoot "target\$target\release"
New-Item -ItemType Directory -Force $binaryDirectory, $resourceDirectory | Out-Null

Copy-Item (Join-Path $releaseDirectory 'nouveau_plugin_rust.dll') `
    (Join-Path $binaryDirectory 'nouveau-plugin-rust.4DX') -Force
Copy-Item (Join-Path $PSScriptRoot 'resources\manifest.json') `
    (Join-Path $resourceDirectory 'manifest.json') -Force

Write-Output "Built package: $contents"