//%attributes = {"invisible":true}
var $json; $response : Text
var $result : Object
var $target : Integer
var PenduServerProcessId : Text

$json:=JSON Stringify({op: "poll"; session: "test-a"; name: "A"; actions: []})
$response:=PENDU SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.state="lobby"; "First player did not join")
$json:=JSON Stringify({op: "poll"; session: "test-b"; name: "B"; actions: []})
$response:=PENDU SERVER REQUEST($json)
$result:=JSON Parse($response)
$target:=$result.available[0].id
$json:=JSON Stringify({op: "poll"; session: "test-b"; actions: [{invite: $target}]})
$response:=PENDU SERVER REQUEST($json)
$json:=JSON Stringify({op: "poll"; session: "test-a"; actions: ["accept"]})
$response:=PENDU SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.state="choosing"; "Invitation was not accepted")
$json:=JSON Stringify({op: "poll"; session: "test-b"; actions: [{word: "CHAT"}]})
$response:=PENDU SERVER REQUEST($json)
$json:=JSON Stringify({op: "poll"; session: "test-a"; actions: []})
$response:=PENDU SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.word="____"; "Secret word leaked")
$json:=JSON Stringify({op: "poll"; session: "test-a"; actions: [{guess: "C"}; {guess: "H"}; {guess: "A"}; {guess: "T"}]})
$response:=PENDU SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.state="won"; "Guesser should win")
$json:=JSON Stringify({op: "poll"; session: "forged"; actions: []})
$response:=PENDU SERVER REQUEST($json)
$response:=Pendu_Server($json)
$result:=JSON Parse($response)
ASSERT(PenduServerProcessId#""; "Relay did not replace the client identity")
ASSERT($result.available.length=1; "Relay reused the forged identity")
LOG EVENT(Into system standard outputs; "PENDU_SMOKE_PASS")
QUIT 4D
