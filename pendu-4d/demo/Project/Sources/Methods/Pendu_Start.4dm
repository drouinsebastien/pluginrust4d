//%attributes = {}
#DECLARE($params : Object)
var $json : Text
var $result : Object
var $process : Integer

If (Count parameters=0)
	CALL WORKER(1; Current method name; {})
	return
End if
SET MENU BAR(1)
$json:=PENDU OPEN
$result:=JSON Parse($json)
If ($result.ok=True)
	If ($result.alreadyOpen#True)
		$process:=New process("Pendu_Pump"; 0; "Pendu synchronisation")
		If ($process<=0)
			$json:=PENDU CLOSE
			$json:=PENDU CLIENT FINISH
			ALERT("Impossible de lancer la synchronisation du pendu.")
		End if
	End if
Else
	ALERT($result.error)
End if
