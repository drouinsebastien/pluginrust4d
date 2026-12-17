//%attributes = {}
#DECLARE ($control : Object; $id : Text; $failure : Object; $failureJson : Text) -> $retry : Boolean
var $json : Text
var $status : Object
$retry:=False
If (($failure.error.kind="reconnecting") | ($failure.error.connection_lost=True))
	$json:=RABBITMQ STATUS($id)
	$status:=JSON Parse($json)
	If ($status.ok=True)
		If (($status.state="reconnecting") | (($status.state="connected") & ($status.consumer_active=True)))
			$retry:=True
			Use ($control)
				$control.reconnecting:=($status.state="reconnecting")
				If ($failure.error.kind#"reconnecting")
					$control.warning:="Interruption détectée : "+$failureJson
				End if
			End use
			If ($status.state="reconnecting")
				DELAY PROCESS(Current process; 15)
			End if
		End if
	End if
End if
