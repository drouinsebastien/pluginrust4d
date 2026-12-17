//%attributes = {}
var $file : 4D.File
var $options; $control : Object
var $config; $queue : Text
var $process : Integer
$control:=Form.control
If (Not($control.finished))
	Form.resultat:="Le consommateur est déjà en cours ou en cours d'arrêt."
Else
	$file:=Folder(fk database folder).file("config.local.json")
	If ($file.exists)
		$options:=JSON Parse(Document to text($file.platformPath))
		If ($options.isolated_server=True)
			$config:=JSON Stringify($options.connection)
			$queue:=Form.queue
			$control:=New shared object("stop"; False; "ready"; False; "finished"; False; "count"; 0; "lastMessage"; ""; "error"; "")
			Form.control:=$control
			Form.config:=$config
			Form.fermeture:=False
			Form.resultat:=""
			Form.etat:="Démarrage en cours..."
			$process:=New process("rabbitmqConsumerWorker"; 0; "RabbitMQ consommateur"; $control; $config; $queue)
			Form.process:=$process
			If ($process=0)
				Use ($control)
					$control.error:="Impossible de créer le processus."
					$control.finished:=True
				End use
			End if
		Else
			Form.resultat:="Configurer isolated_server à true pour un serveur de test."
		End if
	Else
		Form.resultat:="Fichier config.local.json introuvable."
	End if
End if
