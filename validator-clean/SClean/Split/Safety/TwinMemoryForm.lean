import SClean.Split.Safety.SourceForm

/-!
[inferred] Scalar source address bases never use the relocated link register.
-- @ref LLP 0002.003#34-producers — validate address inputs before comparing the two actual accesses.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def twinAddressForm : Arm64.Instr → Bool
  | .memory _ _ _ base _ => decide (base.toNat ≠ 30)
  | _ => true

def twinAddressChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all
    (fun offset => twinAddressForm (Position.source (64*chunk+offset)))

theorem twin_address_chunks : (Array.range 141).all twinAddressChunk = true := by decide +kernel

theorem twin_address_form (index : Nat) (bound : index < 8985) : twinAddressForm (Position.source index) = true := by
  have checked := Array.all_eq_true.mp twin_address_chunks (index/64) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range] at checked
  have row := Array.all_eq_true.mp checked (index%64) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range,show 64*(index/64)+index%64 = index by omega] at row
  exact row

end SClean.Split.Safety
