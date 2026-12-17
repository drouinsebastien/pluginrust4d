//%attributes = {}
var $id; $tag; $json : Text
var $response : Object
If (Form.id="")
	Form.etat:="Connecter d'abord."
Else
	If (Form.tag="")
		Form.etat:="Aucun message à acquitter."
	Else
		$id:=Form.id
		$tag:=Form.tag
		$json:=RABBITMQ ACK($id; $tag)
		Form.resultat:=$json
		$response:=JSON Parse($json)
		If ($response.ok=True)
			Form.tag:=""
			Form.etat:="Acquittement envoyé."
		Else
			Form.etat:="Échec d'acquittement : voir la réponse JSON."
		End if
	End if
End if
