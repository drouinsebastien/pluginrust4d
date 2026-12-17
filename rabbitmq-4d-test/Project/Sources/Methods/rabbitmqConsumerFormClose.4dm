//%attributes = {}
var $control : Object
$control:=Form.control
If ($control.finished)
	CANCEL
Else
	Use ($control)
		$control.stop:=True
	End use
	Form.fermeture:=True
	Form.etat:="Arrêt en cours avant fermeture..."
End if
