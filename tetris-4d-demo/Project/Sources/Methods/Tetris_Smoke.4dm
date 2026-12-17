//%attributes = {"invisible":true}
var $json; $response : Text
var $result : Object
var $target : Integer
var TetrisServerProcessId : Text

$json:=JSON Stringify({op: "poll"; session: "test-a"; name: "A"; actions: []})
$response:=TETRIS SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.ok=True; "First player join failed")
ASSERT($result.state="lobby"; "First player should be in the lobby")
$json:=JSON Stringify({op: "poll"; session: "test-b"; name: "B"; actions: []})
$response:=TETRIS SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.available.length=1; "First player should be available")
$target:=$result.available[0].id
$json:=JSON Stringify({op: "poll"; session: "test-b"; actions: [{invite: $target}]})
$response:=TETRIS SERVER REQUEST($json)
$json:=JSON Stringify({op: "poll"; session: "test-a"; actions: ["accept"]})
$response:=TETRIS SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.ok=True; "Invitation failed")
ASSERT($result.state="playing"; "Match should start")
ASSERT($result.board.length=20; "Wrong board height")
$json:=JSON Stringify({op: "leave"; session: "test-b"})
$response:=TETRIS SERVER REQUEST($json)
$json:=JSON Stringify({op: "poll"; session: "test-a"; actions: []})
$response:=TETRIS SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.state="won"; "Disconnect should award victory")
$json:=JSON Stringify({op: "leave"; session: "test-a"})
$response:=TETRIS SERVER REQUEST($json)

$json:=JSON Stringify({op: "poll"; session: "spoof"; actions: []})
$response:=Tetris_Server($json)
$result:=JSON Parse($response)
ASSERT($result.state="lobby"; "Server wrapper join failed")
ASSERT(Length(TetrisServerProcessId)=32; "Server process identifier missing")
$response:=TETRIS SERVER REQUEST($json)
$result:=JSON Parse($response)
ASSERT($result.available.length=1; "Server wrapper did not replace the supplied session")
$json:=JSON Stringify({op: "leave"})
$response:=Tetris_Server($json)
$json:=JSON Stringify({op: "leave"; session: "spoof"})
$response:=TETRIS SERVER REQUEST($json)
LOG EVENT(Into system standard outputs; "TETRIS_SMOKE_PASS")
QUIT 4D
