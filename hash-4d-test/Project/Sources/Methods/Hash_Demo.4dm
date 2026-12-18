//%attributes = {}
// Calcule tous les hashs d'un texte et les affiche dans une fenetre de resultat
var $input; $response; $report : Text
var $result : Object
var $name : Text

$input:=Request("Texte a hasher :"; "abc")
If (OK=1)
	$response:=HASH COMPUTE(JSON Stringify({op: "all"; text: $input}))
	$result:=JSON Parse($response)
	$report:=""
	For each ($name; $result.hashes)
		$report:=$report+$name+" = "+String($result.hashes[$name])+Char(Carriage return)
	End for each 
	SET TEXT TO PASTEBOARD($report)
	ALERT(String(OB Keys($result.hashes).length)+" hashs calcules (copies dans le presse-papiers).")
End if 
