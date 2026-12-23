var $status : Integer

Case of
	: (FORM Event.code=On Load)
		$status:=WL ENABLE WINDOW(Current form window)
		Form.enabled:=($status=0)
		If (Not(Form.enabled))
			ALERT("Activation du déplacement automatique impossible. Code : "+String($status))
		End if
	: (FORM Event.code=On Unload)
		If (Form.enabled)
			$status:=WL DISABLE WINDOW(Current form window)
			If ($status#0)
				ALERT("Désactivation du déplacement automatique impossible. Code : "+String($status))
			End if
		End if
End case
