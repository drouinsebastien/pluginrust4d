//%attributes = {}
#DECLARE ($control : Object; $config : Text; $queue : Text)
var $response : Object
var $id; $json; $prefetch; $timeout; $tag; $body; $error : Text
var $ok; $active; $lost : Boolean

$id:=""
$error:=""
$active:=False
$lost:=False
$prefetch:="1"
$timeout:="100"
Use ($control)
	$control.reconnecting:=False
	$control.warning:=""
End use

$json:=RABBITMQ CONNECT($config)
$response:=JSON Parse($json)
$ok:=($response.ok=True)
If ($ok)
	$id:=$response.connection
	$json:=RABBITMQ DECLARE QUEUE($id; $queue)
	$response:=JSON Parse($json)
	$ok:=($response.ok=True)
End if
If ($ok)
	$json:=RABBITMQ CONSUME($id; $queue; $prefetch)
	$response:=JSON Parse($json)
	$ok:=($response.ok=True)
	$active:=$ok
	If ($ok)
		Use ($control)
			$control.ready:=True
		End use
	End if
End if
If (Not($ok))
	$error:=$json
End if

While ($ok & Not($control.stop))
	$json:=RABBITMQ NEXT($id; $timeout)
	$response:=JSON Parse($json)
	If ($response.ok=True)
		Use ($control)
			$control.reconnecting:=False
		End use
		If ($response.message#Null)
			$tag:=$response.message.delivery_tag
			If ($response.message.body=Null)
				$body:="base64:"+$response.message.body_base64
			Else
				$body:=$response.message.body
			End if
			Use ($control)
				$control.lastMessage:=$body
				$control.count:=$control.count+1
			End use
			$json:=RABBITMQ CONSUMER ACK($id; $tag)
			$response:=JSON Parse($json)
			If ($response.ok#True)
				$ok:=rabbitmqConsumerRecover($control; $id; $response; $json)
				If (Not($ok))
					$lost:=$response.error.connection_lost
					$error:=$json
				End if
			End if
		Else
			DELAY PROCESS(Current process; 1)
		End if
	Else
		$ok:=rabbitmqConsumerRecover($control; $id; $response; $json)
		If (Not($ok))
			$lost:=$response.error.connection_lost
			$error:=$json
		End if
	End if
End while

If ($active & Not($lost) & Not($control.reconnecting))
	$json:=RABBITMQ CANCEL($id)
	$response:=JSON Parse($json)
	If ($response.ok#True)
		$ok:=False
		$error:=$error+" ; annulation : "+$json
	End if
End if
If ($id#"")
	$json:=RABBITMQ CLOSE($id)
	$response:=JSON Parse($json)
	If ($response.ok#True)
		$ok:=False
		$error:=$error+" ; fermeture : "+$json
	End if
End if
Use ($control)
	$control.error:=$error
	$control.finished:=True
End use
