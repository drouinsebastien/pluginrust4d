//%attributes = {}
var $id; $exchange; $queue; $message; $json : Text
var $response : Object
If (Form.id="")
	Form.etat:="Connecter d'abord."
Else
	$id:=Form.id
	$exchange:=""
	$queue:=Form.queue
	$message:=Form.message
	$json:=RABBITMQ PUBLISH($id; $exchange; $queue; $message)
	Form.resultat:=$json
	$response:=JSON Parse($json)
	If ($response.ok=True)
		Form.etat:="Publication confirmée ; le routage n'est pas garanti."
	Else
		Form.etat:="Échec de publication : voir la réponse JSON."
	End if
End if
