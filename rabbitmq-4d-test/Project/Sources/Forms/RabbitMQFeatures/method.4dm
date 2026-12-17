//%attributes = {}
Case of
	: (Form event code=On Load)
		Form.id:=""
		Form.tag:=""
		Form.queue:="rabbitmq4d.features.queue."+Generate UUID
		Form.source:="rabbitmq4d.features.source."+Generate UUID
		Form.destination:="rabbitmq4d.features.destination."+Generate UUID
		Form.key:="demo"
		Form.kind:="direct"
		Form.missingKey:="non-route."+Generate UUID
		Form.message:="Bonjour fiable depuis 4D"
		Form.recu:=""
		Form.resultat:=""
		Form.info:="Prêt. Connecter puis créer la topologie."
		Form.etat:="Déconnecté"
		Form.closeError:=""
		SET TIMER(60)
	: (Form event code=On Timer)
		If (Form.id#"")
			rabbitmqFeatureAction(Form; "refresh")
		End if
	: (Form event code=On Unload)
		SET TIMER(0)
		If (Form.id#"")
			rabbitmqFeatureAction(Form; "close")
			If (Form.closeError#"")
				ALERT("Erreur à la fermeture de la connexion : "+Form.closeError)
			End if
		End if
End case
