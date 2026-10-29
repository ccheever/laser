import SClean.Split.Safety.SourceForm

/-!
[inferred] The actual comparison/test operands are physical registers; the
single source pool ADR writes x1. Check these forms before reading live terms.
-- @ref LLP 0002.003#34-producers — normalize real control operands without interpreting the zero-register name as a live value.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def controlOperandForm : Arm64.Instr → Bool
  | .compareBranch _ _ register _ | .testBranch _ register _ _ => decide (register.toNat < 31 ∧ register.toNat ≠ 30)
  | .adr false register _ => decide (register = 1)
  | _ => true

def controlOperandChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all
    (fun offset => controlOperandForm (Position.source (64*chunk+offset)))

theorem control_operand_chunks : (Array.range 141).all controlOperandChunk = true := by decide +kernel

theorem control_operand_form (index : Nat) (bound : index < 8985) : controlOperandForm (Position.source index) = true := by
  have checked := Array.all_eq_true.mp control_operand_chunks (index/64) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range] at checked
  have row := Array.all_eq_true.mp checked (index%64) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range,show 64*(index/64)+index%64 = index by omega] at row
  exact row

end SClean.Split.Safety
