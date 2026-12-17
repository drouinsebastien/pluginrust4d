var $event : Object
var $result : Integer

$event:=FORM Event
If ($event.code=On Unload)
	$result:=TRANSPARENCY WINDOW RESTORE
Else 
	$result:=1
	If ($event.code=On Clicked)
		Case of 
			: ($event.objectName="opacity90")
				$result:=TRANSPARENCY WINDOW OPACITY(90)
			: ($event.objectName="opacity70")
				$result:=TRANSPARENCY WINDOW OPACITY(70)
			: ($event.objectName="opacity50")
				$result:=TRANSPARENCY WINDOW OPACITY(50)
			: ($event.objectName="restoreOpacity")
				$result:=TRANSPARENCY WINDOW RESTORE
		End case 
		If ($result=0)
			ALERT("Transparency 4D"; "Le plugin n'a pas pu changer l'opacité de la fenêtre.")
		End if 
	End if 
End if 
