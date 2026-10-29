import STune.Split.Control.Equality
import STune.Split.Control.MemoryForms
import STune.Split.Control.Initial

/-!
[inferred] Extract successful address and payload comparisons from the
symbolic row without treating either as an actual memory fact.
-- @ref LLP 0002.003#34-producers — expose the explicit premises consumed by real memory replay.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem physical_reg (register : Reg) (bound : register.toNat < 31) :
    Recipe.reg ⟨register.toNat,bound⟩ = register := by
  apply BitVec.eq_of_toNat_eq
  rw [Recipe.reg_toNat]

theorem memory_replay (index : Nat) (values after : Symbolic.Pair)
    (load : Bool) (size : Arm64.Size) (rt rn dst base : Reg) (off : Addr) (addr : Address)
    (actual : source index = .memory load size rt rn (.offset off))
    (chosen : selected index = some (.memory load size dst base addr))
    (checked : Symbolic.step index values = some after) :
    ∃ left right, Symbolic.address rn (.offset off) values.source = some left ∧
      Symbolic.address base addr values.target = some right ∧ left = right ∧
      ((load = true ∧ after = ⟨update values.source rt.toNat (atom 2 index 0),update values.target dst.toNat (atom 2 index 0)⟩) ∨
       (load = false ∧ after = values ∧ read values.source rt = read values.target dst)) := by
  unfold Symbolic.step at checked
  rw [actual,chosen] at checked
  simp only [bne_self_eq_false,Bool.false_or,↓reduceIte] at checked
  cases sourceAddress : Symbolic.address rn (.offset off) values.source with
  | none => simp only [sourceAddress,Bind.bind,Option.bind] at checked; contradiction
  | some left =>
    cases targetAddress : Symbolic.address base addr values.target with
    | none => simp only [sourceAddress,targetAddress,Bind.bind,Option.bind] at checked; contradiction
    | some right =>
      simp only [sourceAddress,targetAddress,Bind.bind,Option.bind] at checked
      by_cases equal : left = right
      · simp only [equal,bne_self_eq_false,↓reduceIte] at checked
        refine ⟨left,right,rfl,rfl,equal,?_⟩
        cases load with
        | true => exact Or.inl ⟨rfl,(Option.some.inj checked).symm⟩
        | false =>
          simp only [Bool.false_eq_true,↓reduceIte] at checked
          split at checked
          · rename_i payload
            exact Or.inr ⟨rfl,(Option.some.inj checked).symm,payload⟩
          · contradiction
      · have different : (left != right) = true := bne_iff_ne.mpr equal
        simp only [different,↓reduceIte] at checked
        contradiction

theorem removed_memory_replay (index : Nat) (values after : Symbolic.Pair)
    (size : Arm64.Size) (rt rn : Reg) (off : Addr)
    (actual : source index = .memory true size rt rn (.offset off)) (removed : selected index = none)
    (checked : Symbolic.step index values = some after) :
    after = ⟨update values.source rt.toNat (atom 2 index 0),values.target⟩ := by
  unfold Symbolic.step at checked
  rw [actual,removed] at checked
  exact (Option.some.inj checked).symm

end STune.Split.Control
