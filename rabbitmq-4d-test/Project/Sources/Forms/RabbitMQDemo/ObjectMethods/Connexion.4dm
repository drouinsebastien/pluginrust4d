//%attributes = {}
var $file : 4D.File
var $options; $response : Object
var $config; $json : Text
If (Form.id#"")
	Form.etat:="Déjà connecté."
Else
	$file:=Folder(fk database folder).file("config.local.json")
	If ($file.exists)
		$options:=JSON Parse(Document to text($file.platformPath))
		If ($options.isolated_server=True)
			$config:=JSON Stringify($options.connection)
			$json:=RABBITMQ CONNECT($config)
			Form.resultat:=$json
			$response:=JSON Parse($json)
			If ($response.ok=True)
				Form.id:=$response.connection
				Form.etat:="Connecté : "+Form.id
			Else
				Form.etat:="Échec de connexion : voir la réponse JSON."
			End if
		Else
			Form.etat:="Configurer isolated_server à true pour un serveur de test."
		End if
	Else
		Form.etat:="Fichier config.local.json introuvable."
	End if
End if
