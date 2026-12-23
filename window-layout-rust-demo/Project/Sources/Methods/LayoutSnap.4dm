#DECLARE($side : Integer)

var $status : Integer
$status:=WL SNAP WINDOW(Current form window; $side)
If ($status#0)
	ALERT("Le placement a échoué. Code : "+String($status))
End if
