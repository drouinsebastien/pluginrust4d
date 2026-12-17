//%attributes = {"invisible":true}
var PenduSyncError : Integer
PenduSyncError:=Error
LOG EVENT(Into system standard outputs; "Pendu: erreur "+String(Error)+" dans "+Error method+" ligne "+String(Error line))
