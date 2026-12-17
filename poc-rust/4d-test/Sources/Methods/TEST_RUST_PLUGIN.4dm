//%attributes = {}
var $result : Integer
$result:=RUST POC

If ($result=42)
	ALERT:C41("Le plug-in Rust fonctionne : RUST POC a retourné "+String:C10($result))
Else 
	ALERT:C41("Résultat inattendu du plug-in Rust : "+String:C10($result))
End if 
