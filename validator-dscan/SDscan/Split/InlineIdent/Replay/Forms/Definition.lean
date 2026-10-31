import SDscan.Split.InlineIdent.Replay.Data

/-! [inferred] Ordinary original memory instructions use physical scalar registers and plain addresses.
-- @ref LLP 0002.003#34-producers — check bounded, aligned direct frame homes on actual scalar words.
-/
namespace SDscan.Split.InlineIdent
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def replaySourceMemoryForm : Instr → Bool
  | .memory _ size rt rn mode =>
      decide (size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 31) &&
      (match mode with | .offset _ | .reg .. => true | _ => false) &&
      if rn == 6 then match size,mode with
        | .x,.offset off => decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904)
        | _,_ => false
      else true
  | _ => true

def replaySourceMemoryChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun offset => replaySourceMemoryForm (sourceInstruction (64*chunk+offset))
end SDscan.Split.InlineIdent
