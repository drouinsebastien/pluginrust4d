//%attributes = {}
var $control : Object
$control:=Form.control
If ($control.finished)
	Form.resultat:="Le consommateur est déjà arrêté."
Else
	Use ($control)
		$control.stop:=True
	End use
	Form.etat:="Arrêt en cours..."
End if
