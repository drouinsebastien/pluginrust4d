//%attributes = {}
var $id; $json : Text
var $response : Object
Case of
	: (Form event code=On Load)
		Form.id:=""
		Form.tag:=""
		Form.queue:="rabbitmq4d.demo."+Generate UUID
		Form.message:="Bonjour RabbitMQ depuis 4D"
		Form.recu:=""
		Form.resultat:=""
		Form.etat:="Déconnecté"
	: (Form event code=On Unload)
		If (Form.id#"")
			$id:=Form.id
			$json:=RABBITMQ CLOSE($id)
			$response:=JSON Parse($json)
			If ($response.ok#True)
				ALERT("Erreur à la fermeture de la connexion : "+$json)
			End if
		End if
End case
