//%attributes = {"invisible":true}
var $json; $request; $response; $update; $previousHandler : Text
var $local; $reply; $updated : Object
var $running : Boolean
var PenduSyncError : Integer

$previousHandler:=Method called on error(ek local)
PenduSyncError:=0
ON ERR CALL("Pendu_PumpError"; ek local)
$running:=True
While ($running & (PenduSyncError=0))
	$json:=PENDU CLIENT NEXT
	If (PenduSyncError=0)
		$local:=JSON Parse($json)
	End if
	If (PenduSyncError=0)
		If ($local.ok=True)
			If ($local.open=True)
				$request:=JSON Stringify({op: "poll"; actions: $local.actions})
				If (PenduSyncError=0)
					$response:=Pendu_Server($request)
				End if
				If (PenduSyncError=0)
					$reply:=JSON Parse($response)
				End if
				If (PenduSyncError=0)
					$update:=PENDU CLIENT UPDATE($response)
				End if
				If (PenduSyncError=0)
					$updated:=JSON Parse($update)
				End if
				If (PenduSyncError=0)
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
If (PenduSyncError#0)
	$response:=JSON Stringify({ok: False; error: "Connexion 4D interrompue. Fermez la fenetre et reconnectez-vous."})
	$update:=PENDU CLIENT UPDATE($response)
End if
PenduSyncError:=0
$request:=JSON Stringify({op: "leave"})
If (PenduSyncError=0)
	$response:=Pendu_Server($request)
End if
If (PenduSyncError=0)
	$reply:=JSON Parse($response)
End if
If (PenduSyncError=0)
	If ($reply.ok#True)
		LOG EVENT(Into system standard outputs; "Pendu: le serveur a refuse la deconnexion : "+$response)
	End if
Else
	LOG EVENT(Into system standard outputs; "Pendu: serveur inaccessible pendant la deconnexion.")
End if
$json:=PENDU CLIENT FINISH
ON ERR CALL($previousHandler; ek local)
