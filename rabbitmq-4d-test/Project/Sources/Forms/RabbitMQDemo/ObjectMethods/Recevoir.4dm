//%attributes = {}
var $id; $queue; $json : Text
var $response : Object
If (Form.id="")
	Form.etat:="Connecter d'abord."
Else
	If (Form.tag#"")
		Form.etat:="Acquitter le message reçu avant de lire le suivant."
	Else
		$id:=Form.id
		$queue:=Form.queue
		$json:=RABBITMQ GET($id; $queue)
		Form.resultat:=$json
		$response:=JSON Parse($json)
		If ($response.ok=True)
			If ($response.message=Null)
				Form.recu:=""
				Form.etat:="La queue est vide."
			Else
				Form.tag:=$response.message.delivery_tag
				If ($response.message.body=Null)
					Form.recu:="Binaire (base64) : "+$response.message.body_base64
				Else
					Form.recu:=$response.message.body
				End if
				Form.etat:="Message reçu. Acquittement en attente : "+Form.tag
			End if
		Else
			Form.etat:="Échec de lecture : voir la réponse JSON."
		End if
	End if
End if
