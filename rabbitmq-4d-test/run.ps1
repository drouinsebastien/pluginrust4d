param(
    [string]$Tool4DPath = 'C:\Program Files\4D\4D 21.2 LTS\tool4d\tool4d.exe',
    [string]$ConfigPath = (Join-Path $PSScriptRoot 'config.local.json'),
    [ValidateRange(10, 3600)][int]$TimeoutSeconds = 120
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$bundle = Join-Path $PSScriptRoot 'Plugins\rabbitmq-4d.bundle'
if (-not (Test-Path -LiteralPath $Tool4DPath -PathType Leaf)) { throw "tool4d absent : $Tool4DPath. Aucune installation automatique." }
if (-not (Test-Path -LiteralPath (Join-Path $bundle 'Contents\Windows64\rabbitmq-4d.4DX') -PathType Leaf) -or
    -not (Test-Path -LiteralPath (Join-Path $bundle 'Contents\Resources\manifest.json') -PathType Leaf)) {
    throw "Bundle RabbitMQ absent/incomplet dans $bundle. Copier le bundle construit avant d'executer ; aucune compilation/installation automatique."
}
$options = Get-Content -LiteralPath $ConfigPath -Raw -Encoding UTF8 | ConvertFrom-Json
foreach ($name in @('isolated_server', 'connection', 'queue_prefix', 'test_login_refusal')) {
    if ($null -eq $options.PSObject.Properties[$name]) { throw "Configuration incomplete : $name." }
}
if ($options.isolated_server -isnot [bool] -or -not $options.isolated_server) {
    throw 'Confirmer isolated_server: true uniquement pour un serveur RabbitMQ de test isole.'
}
if ($options.test_login_refusal -isnot [bool]) { throw 'test_login_refusal doit etre booleen.' }
if ($options.queue_prefix -isnot [string] -or $options.queue_prefix.Length -gt 150 -or
    $options.queue_prefix -notmatch '^rabbitmq4d\.[A-Za-z0-9._-]+$') {
    throw 'queue_prefix doit commencer par rabbitmq4d., puis contenir uniquement lettres ASCII, chiffres, point, tiret ou underscore (150 caracteres maximum).'
}
foreach ($name in @('host', 'port', 'username', 'password', 'vhost')) {
    if ($null -eq $options.connection.PSObject.Properties[$name]) { throw "connection.$name requis." }
}
foreach ($name in @('host', 'username', 'password', 'vhost')) {
    if ($options.connection.$name -isnot [string]) { throw "connection.$name doit etre Text." }
}
if ([string]::IsNullOrWhiteSpace($options.connection.host)) { throw 'Host vide.' }
if ($options.connection.port -isnot [int] -and $options.connection.port -isnot [long]) { throw 'Port entier requis.' }
if ($options.connection.port -lt 1 -or $options.connection.port -gt 65535) { throw 'Port hors limites.' }
$runId = [guid]::NewGuid().ToString('N')
$resultPath = Join-Path $PSScriptRoot 'result.json'
$runConfig = Join-Path $PSScriptRoot 'config.run.json'
if (Test-Path -LiteralPath $runConfig) { throw 'config.run.json existe deja : execution concurrente ou fichier a supprimer apres interruption.' }
$options | Add-Member -NotePropertyName 'run_id' -NotePropertyValue $runId -Force
$options | Add-Member -NotePropertyName 'result_path' -NotePropertyValue $resultPath -Force
$process = $null
$started = $false
$stdout = $null
$stderr = $null
try {
    $options | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $runConfig -Encoding UTF8
    if (Test-Path -LiteralPath $resultPath) { Remove-Item -LiteralPath $resultPath }
    $project = Join-Path $PSScriptRoot 'Project\rabbitmq-test.4DProject'
    $arguments = @('--project', "`"$project`"", '--dataless', '--skip-onstartup',
        '--startup-method', 'rabbitmqSmoke', '--user-param', "`"$runConfig`"")
    $process = New-Object System.Diagnostics.Process
    $process.StartInfo.FileName = $Tool4DPath
    $process.StartInfo.Arguments = $arguments -join ' '
    $process.StartInfo.WorkingDirectory = $PSScriptRoot
    $process.StartInfo.UseShellExecute = $false
    $process.StartInfo.RedirectStandardOutput = $true
    $process.StartInfo.RedirectStandardError = $true
    $process.StartInfo.CreateNoWindow = $true
    $started = $process.Start()
    if (-not $started) { throw 'Impossible de demarrer tool4d.' }
    $stdout = $process.StandardOutput.ReadToEndAsync()
    $stderr = $process.StandardError.ReadToEndAsync()
    if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
        Stop-Process -Id $process.Id -ErrorAction SilentlyContinue
        $process.WaitForExit()
        throw "Timeout tool4d ($TimeoutSeconds s). Voir tool4d*.log ; le test n'est pas valide."
    }
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) { throw "tool4d a echoue (code $($process.ExitCode)). Voir tool4d*.log." }
    if (-not (Test-Path -LiteralPath $resultPath -PathType Leaf)) {
        throw 'tool4d n''a produit aucun resultat. Verifier le chargement du plugin et les erreurs 4D dans tool4d*.log.'
    }
    & (Join-Path $PSScriptRoot 'verify.ps1') -ResultPath $resultPath -ExpectedRunId $runId `
        -RequireLoginRefusal:$options.test_login_refusal
}
finally {
    if ($started -and -not $process.HasExited) { Stop-Process -Id $process.Id -ErrorAction SilentlyContinue }
    if ($null -ne $stdout -and $stdout.IsCompleted) {
        $stdout.Result | Set-Content -LiteralPath (Join-Path $PSScriptRoot 'tool4d.stdout.log') -Encoding UTF8
    }
    if ($null -ne $stderr -and $stderr.IsCompleted) {
        $stderr.Result | Set-Content -LiteralPath (Join-Path $PSScriptRoot 'tool4d.stderr.log') -Encoding UTF8
    }
    Remove-Item -LiteralPath $runConfig -ErrorAction SilentlyContinue
    if ($null -ne $process) { $process.Dispose() }
}
