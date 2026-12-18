//%attributes = {}
// Auto-test : chaque algorithme du plugin est verifie sur "123456789" contre Resources/hash-vectors.txt.
// Headless : tool4d --project Project\Hash4DTest.4DProject --startup-method=Hash_Smoke
var $file : 4D.File
var $line; $name; $expected; $key : Text
var $result; $listed : Object
var $failures; $tested : Collection
var $position : Integer

$failures:=New collection
$tested:=New collection

$file:=File("/RESOURCES/hash-vectors.txt")
For each ($line; Split string($file.getText(); "\n"; sk ignore empty strings))
	$line:=Replace string($line; "\r"; "")
	$position:=Position("="; $line)
	$name:=Substring($line; 1; $position-1)
	$expected:=Substring($line; $position+1)
	$result:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: $name; text: "123456789"})))
	If (($result.ok#True) || ($result.hash#$expected))
		$failures.push($name+" attendu "+$expected+" obtenu "+String($result.hash)+String($result.error))
	End if 
	$tested.push($name)
End for each 

// Tous les algorithmes du plugin doivent avoir un vecteur
$listed:=JSON Parse(HASH ALGORITHMS)
For each ($key; $listed.algorithms.extract("name"))
	If ($tested.indexOf($key)<0)
		$failures.push($key+" : aucun vecteur de test")
	End if 
End for each 
If ($listed.algorithms.length#$tested.length)
	$failures.push("Nombre d'algorithmes : "+String($listed.algorithms.length)+" dans le plugin, "+String($tested.length)+" vecteurs")
End if 

// Formats de sortie, entrees, HMAC, PBKDF2, erreurs
$result:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "crc32"; text: "123456789"})))
If ($result.decimal#"3421780262")
	$failures.push("CRC32 decimal")
End if 
$result:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "sha512"; text: "abc"; format: "HEX"})))
If (Substring($result.hash; 1; 16)#"DDAF35A193617ABA")
	$failures.push("format HEX")
End if 
$result:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "md5"; hex: "616263"; format: "base64"})))
If ($result.hash#"kAFQmDzST7DWlj99KOF/cg==")
	$failures.push("entree hex / sortie base64")
End if 
$result:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "sha256"; op: "hmac"; key: "key"; text: "The quick brown fox jumps over the lazy dog"})))
If ($result.hash#"f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8")
	$failures.push("HMAC-SHA256")
End if 
$result:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "sha1"; op: "pbkdf2"; key: "password"; salt: "salt"; iterations: 2; length: 20})))
If ($result.hash#"ea6c014dc72d6f8ccd1ed92ace1d41f0d8de8957")
	$failures.push("PBKDF2-SHA1")
End if 
$result:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "nope"; text: "x"})))
If ($result.ok#False)
	$failures.push("algorithme inconnu doit echouer")
End if 

If ($failures.length=0)
	LOG EVENT(Into system standard outputs; "HASH_SMOKE_PASS "+String($tested.length))
Else 
	LOG EVENT(Into system standard outputs; "HASH_SMOKE_FAIL "+$failures.join(" | "))
End if 
