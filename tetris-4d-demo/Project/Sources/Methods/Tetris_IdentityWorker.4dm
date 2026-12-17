//%attributes = {"invisible":true}
#DECLARE($shared : Object; $slot : Text)
var $first; $second; $response : Text
var $result : Object
var TetrisServerProcessId : Text
$response:=Tetris_Server(JSON Stringify({op: "poll"; session: "spoof"; actions: []}))
$first:=TetrisServerProcessId
$result:=JSON Parse($response)
$response:=Tetris_Server(JSON Stringify({op: "poll"; session: "spoof"; actions: []}))
$second:=TetrisServerProcessId
$response:=Tetris_Server(JSON Stringify({op: "leave"}))
Use ($shared)
	$shared[$slot]:=JSON Stringify({first: $first; second: $second; state: $result.state})
End use
