//%attributes = {"invisible":true}
var $shared; $a; $b : Object
var $p1; $p2; $tries : Integer
$shared:=New shared object("a"; ""; "b"; "")
$p1:=New process("Tetris_IdentityWorker"; 0; "Tetris test a"; $shared; "a")
$p2:=New process("Tetris_IdentityWorker"; 0; "Tetris test b"; $shared; "b")
ASSERT($p1>0; "First process could not start")
ASSERT($p2>0; "Second process could not start")
While ((($shared.a="") | ($shared.b="")) & ($tries<200))
	DELAY PROCESS(Current process; 2)
	$tries:=$tries+1
End while
ASSERT($shared.a#""; "First process did not finish")
ASSERT($shared.b#""; "Second process did not finish")
$a:=JSON Parse($shared.a)
$b:=JSON Parse($shared.b)
ASSERT(Length($a.first)=32; "First identifier invalid")
ASSERT(Length($b.first)=32; "Second identifier invalid")
ASSERT($a.first=$a.second; "First identifier was not stable")
ASSERT($b.first=$b.second; "Second identifier was not stable")
ASSERT($a.first#$b.first; "Different processes reused an identifier")
ASSERT($a.state="lobby"; "First process could not join")
ASSERT($b.state="lobby"; "Second process could not join")
LOG EVENT(Into system standard outputs; "TETRIS_IDENTITIES_PASS")
QUIT 4D
