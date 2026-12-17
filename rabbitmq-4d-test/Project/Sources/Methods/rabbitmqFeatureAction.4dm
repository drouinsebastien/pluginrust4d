//%attributes = {}
#DECLARE ($form : Object; $action : Text)
var $file : 4D.File
var $options; $response : Object
var $id; $queue; $source; $destination; $key; $body; $tag; $kind; $config; $json; $empty : Text
$id:=$form.id
$queue:=$form.queue
$source:=$form.source
$destination:=$form.destination
$key:=$form.key
$body:=$form.message
$tag:=$form.tag
$kind:=$form.kind
$empty:="{}"
$json:=""

If ($action="connect")
	If ($id#"")
		$form.info:="Déjà connecté."
	Else
		$file:=Folder(fk database folder).file("config.local.json")
		If ($file.exists)
			$options:=JSON Parse(Document to text($file.platformPath))
			If ($options.isolated_server=True)
				$options.connection.auto_reconnect:=True
				$config:=JSON Stringify($options.connection)
				$json:=RABBITMQ CONNECT($config)
			Else
				$form.info:="Configurer isolated_server à true pour un serveur de test."
			End if
		Else
			$form.info:="Fichier config.local.json introuvable."
		End if
	End if
Else
	If ($id="")
		$form.info:="Connecter d'abord."
	Else
		Case of
			: ($action="refresh")
				$json:=RABBITMQ STATUS($id)
			: ($action="close")
				$json:=RABBITMQ CLOSE($id)
			: ($action="queue")
				$json:=RABBITMQ DECLARE QUEUE($id; $queue)
			: ($action="source")
				$json:=RABBITMQ DECLARE EXCHANGE($id; $source; $kind)
			: ($action="destination")
				$json:=RABBITMQ DECLARE EXCHANGE($id; $destination; $kind)
			: ($action="bindQueue")
				$json:=RABBITMQ BIND QUEUE($id; $queue; $destination; $key)
			: ($action="bindExchange")
				$json:=RABBITMQ BIND EXCHANGE($id; $destination; $source; $key)
			: ($action="publish")
				$json:=RABBITMQ PUBLISH RELIABLE($id; $source; $key; $body)
			: ($action="unroutable")
				$key:=$form.missingKey
				$source:=""
				$json:=RABBITMQ PUBLISH RELIABLE($id; $source; $key; $body)
			: ($action="get")
				If ($tag="")
					$json:=RABBITMQ GET($id; $queue)
				Else
					$form.info:="Acquitter le message avant une nouvelle lecture."
				End if
			: ($action="ack")
				If ($tag#"")
					$json:=RABBITMQ ACK($id; $tag)
				Else
					$form.info:="Aucun message à acquitter."
				End if
			: ($action="unbindQueue")
				$json:=RABBITMQ UNBIND QUEUE($id; $queue; $destination; $key)
			: ($action="unbindExchange")
				$json:=RABBITMQ UNBIND EXCHANGE($id; $destination; $source; $key)
			: ($action="deleteQueue")
				If ($tag="")
					$json:=RABBITMQ DELETE QUEUE($id; $queue; $empty)
				Else
					$form.info:="Acquitter le message avant de supprimer la queue."
				End if
			: ($action="deleteSource")
				$json:=RABBITMQ DELETE EXCHANGE($id; $source; $empty)
			: ($action="deleteDestination")
				$json:=RABBITMQ DELETE EXCHANGE($id; $destination; $empty)
			Else
				$form.info:="Action inconnue : "+$action
		End case
	End if
End if

If ($json#"")
	$response:=JSON Parse($json)
	If ($action="refresh")
		If ($response.ok=True)
			$form.etat:=$response.state+" | tentative : "+String($response.attempt)
			If (($response.state#"connected") & ($form.tag#""))
				$form.tag:=""
				$form.info:="Connexion interrompue : ancien tag invalide. Ne pas rejouer l'ACK."
			End if
		Else
			$form.etat:="Erreur d'état"
			$form.info:="Échec de STATUS : voir la réponse JSON."
			$form.resultat:=$json
		End if
	Else
		$form.resultat:=$json
		If ($action="close")
			$form.id:=""
			$form.tag:=""
			$form.etat:="Déconnecté"
			If ($response.ok#True)
				$form.closeError:=$json
			Else
				$form.closeError:=""
			End if
		End if
		If ($action="ack")
			$form.tag:=""
		End if
		If ($response.ok=True)
			$form.info:="Action réussie : "+$action
			Case of
				: ($action="connect")
					$form.id:=$response.connection
					$form.etat:="connected | reconnexion activée"
				: ($action="get")
					If ($response.message=Null)
						$form.recu:=""
						$form.info:="Queue vide."
					Else
						$form.tag:=$response.message.delivery_tag
						If ($response.message.body=Null)
							$form.recu:="base64:"+$response.message.body_base64
						Else
							$form.recu:=$response.message.body
						End if
						$form.info:="Message reçu ; acquittement en attente."
					End if
				: ($action="unroutable")
					$form.info:="Attention : le message a été routé ; résultat inattendu."
			End case
		Else
			If (($action="unroutable") & ($response.error.kind="unroutable"))
				$form.info:="Résultat attendu : message non routé."
			Else
				$form.info:="Échec de "+$action+" : "+$response.error.kind+". Voir JSON."
				If ($action="ack")
					$form.info:=$form.info+" Résultat incertain : ne pas rejouer l'ACK."
				End if
			End if
		End if
	End if
End if
