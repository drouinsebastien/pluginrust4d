//%attributes = {}
TRACE
var $0; $options; $response; $result : Object
var $configFile : 4D.File
var $config; $id; $queue; $exchange; $body; $tag; $json; $stage; $detail : Text
var $ok : Boolean

$ok:=False
$id:=""
$stage:="configuration"
$detail:="Fichier config.local.json introuvable."
$configFile:=Folder(fk database folder).file("config.local.json")
If ($configFile.exists)
	$options:=JSON Parse(Document to text($configFile.platformPath))
	If ($options.isolated_server=True)
		$queue:="rabbitmq4d.test."+Generate UUID
		$exchange:=""
		$body:="Bonjour RabbitMQ depuis 4D"
		$config:=JSON Stringify($options.connection)
		$stage:="connexion"
		$json:=RABBITMQ CONNECT($config)
		$response:=JSON Parse($json)
		$ok:=($response.ok=True)
		If ($ok)
			$id:=$response.connection
		Else 
			$detail:=$json
		End if 
		If ($ok)
			$stage:="déclaration de la queue"
			$json:=RABBITMQ DECLARE QUEUE($id; $queue)
			$response:=JSON Parse($json)
			$ok:=($response.ok=True)
			If (Not($ok))
				$detail:=$json
			End if 
		End if 
		If ($ok)
			$stage:="publication"
			$json:=RABBITMQ PUBLISH($id; $exchange; $queue; $body)
			$response:=JSON Parse($json)
			$ok:=($response.ok=True)
			If (Not($ok))
				$detail:=$json
			End if 
		End if 
		If ($ok)
			$stage:="lecture"
			$json:=RABBITMQ GET($id; $queue)
			$response:=JSON Parse($json)
			$ok:=False
			If ($response.ok=True)
				If ($response.message#Null)
					$ok:=($response.message.body=$body)
					If ($ok)
						$tag:=$response.message.delivery_tag
					End if 
				End if 
			End if 
			If (Not($ok))
				$detail:=$json
			End if 
		End if 
		If ($ok)
			$stage:="acquittement"
			$json:=RABBITMQ ACK($id; $tag)
			$response:=JSON Parse($json)
			$ok:=($response.ok=True)
			If (Not($ok))
				$detail:=$json
			End if 
		End if 
		If ($ok)
			$stage:="vérification de la queue vide"
			$json:=RABBITMQ GET($id; $queue)
			$response:=JSON Parse($json)
			$ok:=False
			If ($response.ok=True)
				$ok:=($response.message=Null)
			End if 
			If (Not($ok))
				$detail:=$json
			End if 
		End if 
		If ($id#"")
			$json:=RABBITMQ CLOSE($id)
			$response:=JSON Parse($json)
			If ($response.ok#True)
				If ($ok)
					$stage:="fermeture"
					$detail:=$json
				Else 
					$detail:=$detail+" ; fermeture : "+$json
				End if 
				$ok:=False
			End if 
		End if 
	Else 
		$detail:="Confirmer isolated_server: true dans config.local.json pour un serveur de test isolé."
	End if 
End if 
If ($ok)
	$stage:="terminé"
	$detail:="Connexion, publication, lecture et acquittement réussis."
End if 
$result:=New object("ok"; $ok; "stage"; $stage; "detail"; $detail; "queue"; $queue)
$0:=$result
