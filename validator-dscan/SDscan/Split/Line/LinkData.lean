import SDscan.Split.Line.ContextChecks
import STune.Split.Control.Links

/-! [inferred] The source uses the original saved-link protocol, despite
its prior NEON substitutions. Only BL or a checked LR reload defines x30.
-- @ref LLP 0002.003#34-producers — check the actual predecessor's saved-return instruction forms.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def linkClass : Instr → Bool
  | .memory _ .x 30 6 (.offset off) =>
      decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∈ SPromote.Context.links)
  | .branch true _ => true
  | instruction => decide (30 ∉ (effects instruction).2)

def returnRegister : Instr → Bool
  | .branchReg rn _ => decide (rn = 30)
  | _ => true

def linkCheck (index : Nat) : Bool := match codeAt index with
  | none => true
  | some instruction => linkClass instruction && returnRegister instruction

def linkChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset => linkCheck (64*chunk+offset)

end SDscan.Split.Line
