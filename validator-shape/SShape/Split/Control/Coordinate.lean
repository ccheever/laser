import SShape.Split.Control.Static
import SShape.Lookup

/-! [inferred] Ordinary sites retain one instruction, with the checked new
coordinate and the checked relocation. Changed CFG interiors never use this
adapter; their complete paths are handled at the macro boundary.
-- @ref LLP 0002.003#34-producers — expose exact ordinary emission and PC algebra.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] proposal STune.bundle bundle

 theorem ordinary_parts (index : Nat) (normal : ordinary index = true) :
    ¬ (76 ≤ index ∧ index < 91) ∧ macroAt index = none := by
  simpa only [ordinary,Bool.and_eq_true,Bool.not_eq_true',decide_eq_false_iff_not,Option.isNone_iff_eq_none] using normal

 theorem ordinary_facts (index : Nat) (bound : index < 4419) (normal : ordinary index = true) :
    emitted index = [Certificate.target (point index)] ∧
    point index < 4359 ∧ point (index+1) = point index+1 ∧
    Certificate.target (point index) = Checker.relocated index := by
  have parts := ordinary_parts index normal
  have checked := Sound.checked index bound
  unfold Checker.check at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
  have metadata := checked.1.1.1.1
  have expected : Checker.expectedEmissions index = [point index] := by
    simp [Checker.expectedEmissions,parts.1,parts.2]
  have physical : Checker.physicalWidth index = true := by
    simp [Checker.physicalWidth,parts.1,parts.2]
  have emissions : (row index).emissions = [point index] := metadata.2.2.2.2.2.1.trans expected
  have targetBound := List.all_eq_true.mp checked.1.1.1.2 (point index) (by rw [emissions]; simp)
  have growth := Sound.step index bound
  rw [metadata.2.2.1,physical] at growth
  have literal := checked.2
  simpa [parts.1,parts.2,emitted,emissions] using
    (show emitted index = [Certificate.target (point index)] ∧ point index < 4359 ∧
      point (index+1) = point index+1 ∧ Certificate.target (point index) = Checker.relocated index from
      ⟨by simp [emitted,emissions],of_decide_eq_true targetBound,by simpa using growth,by simpa [parts.1,parts.2] using literal⟩)

 theorem relative_pc (base : Addr) (index : Nat) (off : Addr) (shape : destinationShape index off = true) :
    base+BitVec.ofNat 64 (4*point index)+displacement index off =
      base+BitVec.ofNat 64 (4*point ((BitVec.ofNat 64 (4*index)+off).toNat/4)) := by
  have bounds : (BitVec.ofNat 64 (4*index)+off).toNat%4 = 0 ∧
      (BitVec.ofNat 64 (4*index)+off).toNat < 17676 := of_decide_eq_true shape
  rw [Sound.relative]
  simp only [bytePoint,bounds.2,↓reduceIte,bounds.1,Nat.add_zero]

 theorem source_destination (base : Addr) (index : Nat) (off : Addr) (shape : destinationShape index off = true) :
    base+BitVec.ofNat 64 (4*index)+off =
      base+BitVec.ofNat 64 (4*((BitVec.ofNat 64 (4*index)+off).toNat/4)) := by
  have bounds : (BitVec.ofNat 64 (4*index)+off).toNat%4 = 0 ∧
      (BitVec.ofNat 64 (4*index)+off).toNat < 17676 := of_decide_eq_true shape
  have arithmetic : 4*((BitVec.ofNat 64 (4*index)+off).toNat/4) = (BitVec.ofNat 64 (4*index)+off).toNat := by omega
  rw [arithmetic,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  bv_omega

 theorem target_singleton (index : Nat) (bound : index < 4359) (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    Word.Located shapedImage [Certificate.target index] state :=
  ⟨⟨index,by rw [DecodeFacts.instruction_count]; exact bound,Lookup.target index bound,pc⟩,trivial⟩

end SShape.Split.Control
