//%attributes = {}
var $control; $response; $closed : Object
var $config; $id; $exchange; $queue; $message; $json; $closeJson : Text
$control:=Form.control
If (($control.ready=True) & ($control.finished=False) & ($control.stop=False))
	$config:=Form.config
	$queue:=Form.queue
	$message:=Form.message
	$exchange:=""
	$json:=RABBITMQ CONNECT($config)
	$response:=JSON Parse($json)
	If ($response.ok=True)
		$id:=$response.connection
		$json:=RABBITMQ PUBLISH($id; $exchange; $queue; $message)
		$response:=JSON Parse($json)
		If ($response.ok=True)
			Form.resultat:="Publication confirmée (le routage n'est pas garanti) : "+$json
		Else
			Form.resultat:="Échec de publication : "+$json
		End if
		$closeJson:=RABBITMQ CLOSE($id)
		$closed:=JSON Parse($closeJson)
		If ($closed.ok#True)
			Form.resultat:=Form.resultat+" ; erreur de fermeture : "+$closeJson
		End if
	Else
		Form.resultat:="Échec de connexion du producteur : "+$json
	End if
Else
	Form.resultat:="Démarrer le consommateur et attendre qu'il soit en écoute."
End if
