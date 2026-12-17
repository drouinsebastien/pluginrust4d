//%attributes = {"executedOnServer":true}
#DECLARE($request : Text) : Text
var $obj : Object
var $json : Text
var TetrisServerProcessId : Text

If (TetrisServerProcessId="")
	TetrisServerProcessId:=Generate UUID
End if
$obj:=JSON Parse($request)
$obj.session:=TetrisServerProcessId
$obj.name:=Current user
$json:=JSON Stringify($obj)
return TETRIS SERVER REQUEST($json)
