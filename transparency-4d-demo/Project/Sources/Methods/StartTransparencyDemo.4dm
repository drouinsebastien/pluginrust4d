#DECLARE($params : Object)

var $title : Text
var $window; $left; $top; $right; $bottom : Integer
var $i : Integer

If (Count parameters=0)
	CALL WORKER(1; Current method name; {})
	return
End if

$title:="transparency-4d Demo"
ARRAY LONGINT($windows; 0)
WINDOW LIST($windows)
For ($i; 1; Size of array($windows))
	$window:=$windows{$i}
	If (Window process($window)=Current process) && (Get window title($window)=$title)
		GET WINDOW RECT($left; $top; $right; $bottom; $window)
		SET WINDOW RECT($left; $top; $right; $bottom; $window)
		return
	End if
End for

SET MENU BAR(1)
$window:=Open form window("TransparencyDemo"; Plain form window; Horizontally centered; Vertically centered)
SET WINDOW TITLE($title; $window)
DIALOG("TransparencyDemo"; $params; *)
