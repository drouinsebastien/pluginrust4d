//%attributes = {}
var $id; $queue; $json : Text
var $response : Object
If (Form.id="")
	Form.etat:="Connecter d'abord."
Else
	$id:=Form.id
	$queue:=Form.queue
	$json:=RABBITMQ DECLARE QUEUE($id; $queue)
	Form.resultat:=$json
	$response:=JSON Parse($json)
	If ($response.ok=True)
		Form.etat:="Queue déclarée."
	Else
		Form.etat:="Échec de déclaration : voir la réponse JSON."
	End if
End if
