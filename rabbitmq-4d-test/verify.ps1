param(
    [Parameter(Mandatory = $true)][string]$ResultPath,
    [string]$ExpectedRunId = '',
    [switch]$RequireLoginRefusal
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Assert-Property($Object, [string]$Name) {
    if ($null -eq $Object -or $null -eq $Object.PSObject.Properties[$Name]) {
        throw "Propriete requise absente : $Name."
    }
}

$report = Get-Content -LiteralPath $ResultPath -Raw -Encoding UTF8 | ConvertFrom-Json
foreach ($name in @('schema_version', 'run_id', 'queue', 'message', 'login_refusal_requested', 'steps')) {
    Assert-Property $report $name
}
if ($report.schema_version -ne 1) { throw 'Version de rapport incorrecte.' }
if ($report.run_id -isnot [string] -or $report.run_id -notmatch '^[0-9a-f]{32}$') {
    throw 'Identifiant de test invalide.'
}
if ($ExpectedRunId -and $report.run_id -cne $ExpectedRunId) { throw 'Resultat ancien ou provenant d''un autre test.' }
if ($report.queue -isnot [string] -or $report.queue -notmatch '^rabbitmq4d\.[A-Za-z0-9._-]+\.[0-9A-Fa-f]{32}$') {
    throw 'Nom de queue de test non unique ou hors prefixe reserve.'
}
$body = 'Bonjour RabbitMQ ' + [char]0x2014 + ' caf' + [char]0xE9 + ', ' +
    [char]0xE9 + 't' + [char]0xE9 + ', ' + [char]0x4E2D + [char]0x6587 + ', ' +
    [char]::ConvertFromUtf32(0x1F407) + "`r`nDeuxi" + [char]0xE8 + 'me ligne'
if ($report.message -isnot [string] -or $report.message -cne $body) { throw 'Texte Unicode de reference incorrect.' }
if ($report.login_refusal_requested -isnot [bool]) { throw 'Option de refus de login invalide.' }
if ($RequireLoginRefusal -and -not $report.login_refusal_requested) { throw 'Test de refus de login absent.' }
$expected = @(
    'connect', 'declare_queue', 'get_initial_empty', 'publish', 'get', 'ack', 'get_empty',
    'publish_unacked', 'get_unacked', 'close_unacked', 'closed_id', 'connect_redelivery',
    'get_redelivery', 'ack_redelivery', 'get_empty_redelivery', 'close', 'invalid_id'
)
if ($report.login_refusal_requested) { $expected += 'login_refused' }
if ($report.steps -isnot [array] -or $report.steps.Count -ne $expected.Count) {
    throw "Nombre d'etapes incorrect : attendu $($expected.Count). Le test 4D est incomplet."
}
$by = @{}
for ($i = 0; $i -lt $expected.Count; $i++) {
    $item = $report.steps[$i]
    Assert-Property $item 'step'
    Assert-Property $item 'response'
    if ($item.step -cne $expected[$i]) { throw "Etape incorrecte a l'indice $i : $($item.step)." }
    Assert-Property $item.response 'ok'
    if ($item.response.ok -isnot [bool]) { throw "ok doit etre booleen : $($item.step)." }
    $refusal = $item.step -in @('closed_id', 'invalid_id', 'login_refused')
    if ($item.response.ok -eq $refusal) { throw "Statut incorrect : $($item.step)." }
    $by[$item.step] = $item
}
foreach ($name in @('connect', 'connect_redelivery')) {
    Assert-Property $by[$name].response 'connection'
    if ($by[$name].response.connection -isnot [string] -or
        [string]::IsNullOrWhiteSpace($by[$name].response.connection)) {
        throw "Identifiant de connexion absent : $name."
    }
}
foreach ($name in @('get_initial_empty', 'get_empty', 'get_empty_redelivery')) {
    Assert-Property $by[$name].response 'message'
    if ($null -ne $by[$name].response.message) { throw "La queue doit etre vide : $name." }
}
foreach ($name in @('get', 'get_unacked', 'get_redelivery')) {
    Assert-Property $by[$name].response 'message'
    $message = $by[$name].response.message
    Assert-Property $message 'body'
    Assert-Property $message 'delivery_tag'
    if ($message.body -isnot [string] -or $message.body -cne $body) {
        throw "Corruption du texte Unicode : $name."
    }
    if ($message.delivery_tag -isnot [string] -or
        $message.delivery_tag -notmatch '^(?:[1-9][0-9]*:)?[1-9][0-9]*$') {
        throw "delivery_tag invalide : $name."
    }
}
foreach ($pair in @(@('ack', 'get'), @('ack_redelivery', 'get_redelivery'))) {
    Assert-Property $by[$pair[0]] 'delivery_tag'
    if ($by[$pair[0]].delivery_tag -cne $by[$pair[1]].response.message.delivery_tag) {
        throw "ACK ne correspond pas au delivery_tag recu : $($pair[0])."
    }
}
Assert-Property $by['get_redelivery'].response.message 'redelivered'
if ($by['get_redelivery'].response.message.redelivered -isnot [bool] -or
    -not $by['get_redelivery'].response.message.redelivered) {
    throw 'La remise en queue ne signale pas une nouvelle livraison.'
}
Write-Output "OK : RabbitMQ, Unicode, ACK manuel/remise en queue, queue vide, fermeture et identifiants refuses ($($expected.Count) etapes)."
