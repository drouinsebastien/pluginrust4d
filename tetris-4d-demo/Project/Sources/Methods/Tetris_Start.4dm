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
$json:=TETRIS OPEN
$result:=JSON Parse($json)
If ($result.ok=True)
	If ($result.alreadyOpen#True)
		$process:=New process("Tetris_Pump"; 0; "Tetris synchronisation")
		If ($process<=0)
			$json:=TETRIS CLOSE
			$json:=TETRIS CLIENT FINISH
			ALERT("Impossible de lancer la synchronisation Tetris.")
		End if
	End if
Else
	ALERT($result.error)
End if
