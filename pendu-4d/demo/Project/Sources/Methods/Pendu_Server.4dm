//%attributes = {"executedOnServer":true}
#DECLARE($request : Text) : Text
var $obj : Object
var $json : Text
var PenduServerProcessId : Text

If (PenduServerProcessId="")
	PenduServerProcessId:=Generate UUID
End if
$obj:=JSON Parse($request)
$obj.session:=PenduServerProcessId
$obj.name:=Current user
$json:=JSON Stringify($obj)
return PENDU SERVER REQUEST($json)
