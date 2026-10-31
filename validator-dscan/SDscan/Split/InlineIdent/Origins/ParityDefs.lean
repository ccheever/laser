import SDscan.Split.InlineIdent.Origins.Clean

/-! [observed] Finite frame-base parity between clean words and selected tune words.
-- @ref LLP 0002.003#34-producers — check the full finite property before using provenance transport.
-/
namespace SDscan.Split.InlineIdent
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def frameParityAt (index : Nat) : Bool :=
  match STune.Certificate.source index,STune.Certificate.selected index with
  | .memory _ _ _ sourceBase _,some (.memory _ _ _ targetBase _) =>
      decide (sourceBase = 6 ↔ targetBase = 6)
  | _,_ => true

def frameParityChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (6027-64*chunk))).all (fun offset => frameParityAt (64*chunk+offset))

end SDscan.Split.InlineIdent
