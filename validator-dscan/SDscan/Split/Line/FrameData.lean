import SDscan.Split.Line.ScopedStores

/-! [inferred] Every direct frame access is a bounded aligned word.
Ordinary direct stores exclude the protected root and return slots.
-- @ref LLP 0002.003#34-producers — discharge direct-frame provenance by finite source checks.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def frameClass : Instr → Bool
  | instruction@(.memory load size _ 6 (.offset off)) =>
      decide (size = .x ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904) &&
      (load || isLinkSpill instruction || isRootStore instruction || decide (off.toNat ∉ protectedSlots))
  | .memory _ _ _ 6 _ => false
  | _ => true

def frameCheck (index : Nat) : Bool := match codeAt index with
  | none => true
  | some instruction => frameClass instruction

def frameChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset => frameCheck (64*chunk+offset)

end SDscan.Split.Line
