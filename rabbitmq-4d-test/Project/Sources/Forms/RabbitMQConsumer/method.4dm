//%attributes = {}
var $control : Object
Case of
	: (Form event code=On Load)
		Form.queue:="rabbitmq4d.consumer."+Generate UUID
		Form.message:="Bonjour depuis le consommateur 4D"
		Form.config:=""
		Form.recu:=""
		Form.nombre:="0"
		Form.resultat:=""
		Form.etat:="Arrêté."
		Form.process:=0
		Form.fermeture:=False
		Form.control:=New shared object("stop"; False; "ready"; False; "finished"; True; "count"; 0; "lastMessage"; ""; "error"; "")
		SET TIMER(15)
	: (Form event code=On Timer)
		rabbitmqConsumerFormRefresh
	: (Form event code=On Close Box)
		rabbitmqConsumerFormClose
	: (Form event code=On Unload)
		SET TIMER(0)
		$control:=Form.control
		If (Not($control.finished))
			Use ($control)
				$control.stop:=True
			End use
		End if
		Form.config:=""
End case
