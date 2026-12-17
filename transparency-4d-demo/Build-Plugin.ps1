$ErrorActionPreference = 'Stop'

$repositoryRoot = Split-Path -Parent $PSScriptRoot
$pluginSource = Join-Path $repositoryRoot 'Plugins_src\transparency-4d'
& (Join-Path $pluginSource 'build-package.ps1')
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

$sourceBundle = Join-Path $pluginSource 'transparency-4d.bundle'
$targetBundle = Join-Path $PSScriptRoot 'Plugins\transparency-4d.bundle'
New-Item -ItemType Directory -Force $targetBundle | Out-Null
Copy-Item (Join-Path $sourceBundle '*') -Destination $targetBundle -Recurse -Force

if (-not (Test-Path (Join-Path $targetBundle 'Contents\Windows64\transparency-4d.4DX'))) {
    throw 'The Windows x64 plugin binary was not staged.'
}

Write-Output "Staged plugin: $targetBundle"
