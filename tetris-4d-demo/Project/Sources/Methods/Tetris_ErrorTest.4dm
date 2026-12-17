//%attributes = {"invisible":true}
var $previous : Text
var $invalid : Object
var TetrisSyncError : Integer
$previous:=Method called on error(ek local)
ON ERR CALL("Tetris_PumpError"; ek local)
TetrisSyncError:=0
Tetris_Pump
ASSERT(Method called on error(ek local)="Tetris_PumpError"; "Le gestionnaire precedent n'a pas ete restaure")
TetrisSyncError:=0
$invalid:=JSON Parse("{")
ASSERT(TetrisSyncError#0; "Le gestionnaire n'a pas detecte l'erreur")
ON ERR CALL($previous; ek local)
LOG EVENT(Into system standard outputs; "TETRIS_ERROR_TEST_PASS")
QUIT 4D
