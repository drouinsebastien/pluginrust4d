//%attributes = {"invisible":true}
var $json; $request; $response; $update; $previousHandler : Text
var $local; $reply; $updated : Object
var $running : Boolean
var TetrisSyncError : Integer

$previousHandler:=Method called on error(ek local)
TetrisSyncError:=0
ON ERR CALL("Tetris_PumpError"; ek local)
$running:=True
While ($running & (TetrisSyncError=0))
	$json:=TETRIS CLIENT NEXT
	If (TetrisSyncError=0)
		$local:=JSON Parse($json)
	End if
	If (TetrisSyncError=0)
		If ($local.ok=True)
			If ($local.open=True)
				$request:=JSON Stringify({op: "poll"; actions: $local.actions})
				If (TetrisSyncError=0)
					$response:=Tetris_Server($request)
				End if
				If (TetrisSyncError=0)
					$reply:=JSON Parse($response)
				End if
				If (TetrisSyncError=0)
					$update:=TETRIS CLIENT UPDATE($response)
				End if
				If (TetrisSyncError=0)
					$updated:=JSON Parse($update)
				End if
				If (TetrisSyncError=0)
					If ($updated.ok#True)
						ALERT($updated.error)
						$running:=False
					Else
						If ($reply.ok#True)
							$running:=False
						Else
							DELAY PROCESS(Current process; 6)
						End if
					End if
				End if
			Else
				$running:=False
			End if
		Else
			ALERT($local.error)
			$running:=False
		End if
	End if
End while
If (TetrisSyncError#0)
	$response:=JSON Stringify({ok: False; error: "Connexion 4D interrompue. Fermez la fenetre et reconnectez-vous."})
	$update:=TETRIS CLIENT UPDATE($response)
End if
TetrisSyncError:=0
$request:=JSON Stringify({op: "leave"})
If (TetrisSyncError=0)
	$response:=Tetris_Server($request)
End if
If (TetrisSyncError=0)
	$reply:=JSON Parse($response)
End if
If (TetrisSyncError=0)
	If ($reply.ok#True)
		LOG EVENT(Into system standard outputs; "Tetris: le serveur a refuse la deconnexion : "+$response)
	End if
Else
	LOG EVENT(Into system standard outputs; "Tetris: serveur inaccessible pendant la deconnexion.")
End if
$json:=TETRIS CLIENT FINISH
ON ERR CALL($previousHandler; ek local)
