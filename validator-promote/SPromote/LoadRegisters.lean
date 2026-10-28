import SPromote.ShapeWrites
import SPromote.Sequential

/-!
[inferred] Checked scalar loads preserve the frame base and reserved registers.
-- @ref LLP 0002.003#118-s4-the-route — consume full write summaries for generic memory cases.
-/
namespace SPromote.LoadRegisters
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem excludes_write (raw : Static.Row) (instruction : Arm64.Instr) (destination : Fin 31)
    (checked : SourceShape.rowCheck raw instruction = true) (notCall : raw.call = false)
    (writes : destination.val ∈ raw.definitions) : destination ≠ 6 ∧ destination ≠ 18 ∧ destination ≠ 29 := by
  have shape := ShapeSound.valid raw instruction checked
  refine ⟨?_,?_,?_⟩
  · intro same
    have value : destination.val = (6 : Nat) := by rw [same]; rfl
    exact shape.noBase (value ▸ writes)
  · intro same
    have value : destination.val = (18 : Nat) := by rw [same]; rfl
    exact shape.noReserved18 (value ▸ writes)
  · intro same
    have value : destination.val = (29 : Nat) := by rw [same]; rfl
    exact shape.noReserved29 notCall (value ▸ writes)

theorem excludes (position context index : Nat) (raw : Static.Row) (destination : Fin 31)
    (size : Arm64.Size) (base : Arm64.Reg) (address : Arm64.Address)
    (checked : Sequential.Checks position raw context index (.memory true size (Recipe.reg destination) base address)) :
    destination ≠ 6 ∧ destination ≠ 18 ∧ destination ≠ 29 := by
  have shape := ShapeSound.valid raw _ checked.sourceShape
  have writes := ShapeWrites.load destination size base address _ checked.rawShape
  refine ⟨?_,?_,?_⟩
  · intro same
    have value : destination.val = (6 : Nat) := by rw [same]; rfl
    exact shape.noBase (value ▸ writes)
  · intro same
    have value : destination.val = (18 : Nat) := by rw [same]; rfl
    exact shape.noReserved18 (value ▸ writes)
  · intro same
    have value : destination.val = (29 : Nat) := by rw [same]; rfl
    exact shape.noReserved29 checked.notCall (value ▸ writes)

#print axioms excludes
end SPromote.LoadRegisters
