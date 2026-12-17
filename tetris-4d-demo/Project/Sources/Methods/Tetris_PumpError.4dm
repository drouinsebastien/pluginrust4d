//%attributes = {"invisible":true}
var TetrisSyncError : Integer
TetrisSyncError:=Error
LOG EVENT(Into system standard outputs; "Tetris: erreur "+String(Error)+" dans "+Error method+" ligne "+String(Error line))
