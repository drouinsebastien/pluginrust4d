//%attributes = {}
var $control : Object
$control:=Form.control
If ((Form.process>0) & Not($control.finished))
	If (Process state(Form.process)<0)
		Use ($control)
			If (Not($control.finished))
				$control.error:="Processus interrompu : redémarrer 4D pour libérer une éventuelle connexion."
				$control.finished:=True
			End if
		End use
	End if
End if
Form.nombre:=String($control.count)
Form.recu:=$control.lastMessage
If (OB Is defined($control; "warning"))
	If ($control.warning#"")
		Form.resultat:=$control.warning
	End if
End if
If ($control.finished)
	If ($control.error#"")
		Form.etat:="Erreur du consommateur."
		Form.resultat:=$control.error
		Form.fermeture:=False
	Else
		Form.etat:="Arrêté."
		If (Form.fermeture)
			CANCEL
		End if
	End if
Else
	If ($control.stop)
		Form.etat:="Arrêt en cours..."
	Else
		If ($control.reconnecting=True)
			Form.etat:="Reconnexion automatique en cours..."
		Else
			If ($control.ready)
				Form.etat:="En écoute : acquittement automatique."
			Else
				Form.etat:="Démarrage en cours..."
			End if
		End if
	End if
End if
