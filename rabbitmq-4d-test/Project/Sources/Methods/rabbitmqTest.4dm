//%attributes = {}
var $result : Object
$result:=rabbitmqTestCore
If ($result.ok)
	ALERT("Test RabbitMQ réussi."+Char(13)+$result.detail+Char(13)+"Queue de test : "+$result.queue)
Else
	ALERT("Échec du test RabbitMQ : "+$result.stage+Char(13)+$result.detail)
End if
