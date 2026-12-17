//%attributes = {}
TRACE
var $configPath; $config; $id; $json; $queue; $exchange; $body; $tag; $invalidId; $badConfig : Text
var $options; $report; $r; $connected; $refusedOptions : Object
var $steps : Collection
var $status; $attempt : Integer
$status:=Get database parameter(User param value; $configPath)
If ($configPath="")
	LOG EVENT(Into Windows log events; "rabbitmqSmoke : configuration user-param manquante"; Error message)
Else 
	$options:=JSON Parse(Document to text($configPath))
	$steps:=New collection
	$queue:=$options.queue_prefix+"."+Generate UUID
	$exchange:=""
	$body:="Bonjour RabbitMQ — café, été, 中文, 🐇"+Char(13)+Char(10)+"Deuxième ligne"
	$report:=New object("schema_version"; 1; "run_id"; $options.run_id; "queue"; $queue; "message"; $body; "login_refusal_requested"; $options.test_login_refusal; "steps"; $steps)
	If ($options.isolated_server=True)
		$config:=JSON Stringify($options.connection)
		$json:=RABBITMQ CONNECT($config)
		$connected:=JSON Parse($json)
		$steps.push(New object("step"; "connect"; "response"; $connected))
		If ($connected.ok=True)
			$id:=$connected.connection
			$json:=RABBITMQ DECLARE QUEUE($id; $queue)
			$r:=JSON Parse($json)
			$steps.push(New object("step"; "declare_queue"; "response"; $r))
			If ($r.ok=True)
				$json:=RABBITMQ GET($id; $queue)
				$steps.push(New object("step"; "get_initial_empty"; "response"; JSON Parse($json)))
				$json:=RABBITMQ PUBLISH($id; $exchange; $queue; $body)
				$r:=JSON Parse($json)
				$steps.push(New object("step"; "publish"; "response"; $r))
				If ($r.ok=True)
					$attempt:=0
					Repeat 
						$json:=RABBITMQ GET($id; $queue)
						$r:=JSON Parse($json)
						$attempt:=$attempt+1
						If (($r.ok=True) & ($r.message=Null))
							DELAY PROCESS(Current process; 6)
						End if 
					Until (($r.ok#True) | ($r.message#Null) | ($attempt>=50))
					$steps.push(New object("step"; "get"; "response"; $r; "attempts"; $attempt))
					If (($r.ok=True) & ($r.message#Null))
						$tag:=$r.message.delivery_tag
						$json:=RABBITMQ ACK($id; $tag)
						$steps.push(New object("step"; "ack"; "response"; JSON Parse($json); "delivery_tag"; $tag))
						$json:=RABBITMQ GET($id; $queue)
						$steps.push(New object("step"; "get_empty"; "response"; JSON Parse($json)))
						// Une deuxième livraison est fermée sans ACK pour vérifier la remise en queue.
						$json:=RABBITMQ PUBLISH($id; $exchange; $queue; $body)
						$steps.push(New object("step"; "publish_unacked"; "response"; JSON Parse($json)))
						$attempt:=0
						Repeat 
							$json:=RABBITMQ GET($id; $queue)
							$r:=JSON Parse($json)
							$attempt:=$attempt+1
							If (($r.ok=True) & ($r.message=Null))
								DELAY PROCESS(Current process; 6)
							End if 
						Until (($r.ok#True) | ($r.message#Null) | ($attempt>=50))
						$steps.push(New object("step"; "get_unacked"; "response"; $r; "attempts"; $attempt))
					End if 
				End if 
			End if 
			$json:=RABBITMQ CLOSE($id)
			$steps.push(New object("step"; "close_unacked"; "response"; JSON Parse($json)))
			$json:=RABBITMQ GET($id; $queue)
			$steps.push(New object("step"; "closed_id"; "response"; JSON Parse($json)))
			$json:=RABBITMQ CONNECT($config)
			$connected:=JSON Parse($json)
			$steps.push(New object("step"; "connect_redelivery"; "response"; $connected))
			If ($connected.ok=True)
				$id:=$connected.connection
				$attempt:=0
				Repeat 
					$json:=RABBITMQ GET($id; $queue)
					$r:=JSON Parse($json)
					$attempt:=$attempt+1
					If (($r.ok=True) & ($r.message=Null))
						DELAY PROCESS(Current process; 6)
					End if 
				Until (($r.ok#True) | ($r.message#Null) | ($attempt>=50))
				$steps.push(New object("step"; "get_redelivery"; "response"; $r; "attempts"; $attempt))
				If (($r.ok=True) & ($r.message#Null))
					$tag:=$r.message.delivery_tag
					$json:=RABBITMQ ACK($id; $tag)
					$steps.push(New object("step"; "ack_redelivery"; "response"; JSON Parse($json); "delivery_tag"; $tag))
				End if 
				$json:=RABBITMQ GET($id; $queue)
				$steps.push(New object("step"; "get_empty_redelivery"; "response"; JSON Parse($json)))
				$json:=RABBITMQ CLOSE($id)
				$steps.push(New object("step"; "close"; "response"; JSON Parse($json)))
			End if 
		End if 
		$invalidId:="invalid-"+Generate UUID
		$json:=RABBITMQ GET($invalidId; $queue)
		$steps.push(New object("step"; "invalid_id"; "response"; JSON Parse($json)))
		If ($options.test_login_refusal=True)
			$refusedOptions:=JSON Parse($config)
			$refusedOptions.username:="rabbitmq4d-denied-"+Generate UUID
			$refusedOptions.password:=Generate UUID
			$badConfig:=JSON Stringify($refusedOptions)
			$json:=RABBITMQ CONNECT($badConfig)
			$r:=JSON Parse($json)
			$steps.push(New object("step"; "login_refused"; "response"; $r))
			If ($r.ok=True)
				$id:=$r.connection
				$json:=RABBITMQ CLOSE($id)
				$steps.push(New object("step"; "close_unexpected_login"; "response"; JSON Parse($json)))
			End if 
		End if 
	Else 
		$report.setup_error:="Utiliser exclusivement un serveur RabbitMQ de test isolé."
	End if 
	TEXT TO DOCUMENT($options.result_path; JSON Stringify($report))
End if 
