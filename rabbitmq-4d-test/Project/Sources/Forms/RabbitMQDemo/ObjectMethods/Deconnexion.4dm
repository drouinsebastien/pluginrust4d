//%attributes = {}
var $id; $json : Text
var $response : Object
If (Form.id="")
	Form.etat:="Aucune connexion ouverte."
Else
	$id:=Form.id
	$json:=RABBITMQ CLOSE($id)
	Form.resultat:=$json
	$response:=JSON Parse($json)
	Form.id:=""
	Form.tag:=""
	If ($response.ok=True)
		Form.etat:="Déconnecté. Tout message non acquitté est remis en queue."
	Else
		Form.etat:="Erreur de fermeture : voir la réponse JSON."
	End if
End if
