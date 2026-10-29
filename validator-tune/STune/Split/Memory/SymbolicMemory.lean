import STune.Split.Memory.Equality

/-!
[inferred] Successful symbolic memory steps expose a common address term and
actual store-payload equality obligations. Fresh load syntax remains distinct
from its real memory interpretation in MemoryStep.
-- @ref LLP 0002.003#34-producers — extract accepted memory recipes using proved structural equality.
-/
namespace STune.Split.Memory.SymbolicMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem retained (index : Nat) (values result : Symbolic.Pair) (load : Bool) (size : Size)
    (rt rn destination base : Reg) (offset : Addr) (mode : Address)
    (source : Certificate.source index = .memory load size rt rn (.offset offset))
    (target : Certificate.selected index = some (.memory load size destination base mode))
    (checked : Symbolic.step index values = some result) :
    ∃ term, Symbolic.address rn (.offset offset) values.source = some term ∧
      Symbolic.address base mode values.target = some term ∧
      (if load then result =
        ⟨SClean.Symbolic.update values.source rt.toNat (SClean.Symbolic.atom 2 index 0),
         SClean.Symbolic.update values.target destination.toNat (SClean.Symbolic.atom 2 index 0)⟩
       else SClean.Expressions.read values.source rt = SClean.Expressions.read values.target destination ∧ result = values) := by
  unfold Symbolic.step at checked
  rw [source,target] at checked
  dsimp only at checked
  have loadSame : (load != load) = false := by simp
  have sizeSame : (size != size) = false := by simp
  simp only [loadSame,sizeSame,Bool.false_or,Bool.false_eq_true,↓reduceIte] at checked
  cases left : Symbolic.address rn (.offset offset) values.source with
  | none => simp only [left,Bind.bind,Option.bind] at checked; contradiction
  | some first =>
    cases right : Symbolic.address base mode values.target with
    | none => simp only [left,right,Bind.bind,Option.bind] at checked; contradiction
    | some second =>
      simp only [left,right,Bind.bind,Option.bind] at checked
      by_cases equal : first = second
      · subst second
        have noDiff : (first != first) = false := by simp
        rw [noDiff] at checked
        try dsimp only at checked
        cases load with
        | true => exact ⟨first,rfl,rfl,(Option.some.inj checked).symm⟩
        | false =>
          simp only [Bool.false_eq_true,↓reduceIte] at checked ⊢
          split at checked
          · rename_i payload
            exact ⟨first,rfl,rfl,payload,(Option.some.inj checked).symm⟩
          · contradiction
      · have differs : (first != second) = true := by simpa only [bne_iff_ne] using equal
        rw [differs] at checked
        contradiction

theorem removed (index : Nat) (values result : Symbolic.Pair) (size : Size) (rt rn : Reg) (offset : Addr)
    (source : Certificate.source index = .memory true size rt rn (.offset offset))
    (target : Certificate.selected index = none) (checked : Symbolic.step index values = some result) :
    result = ⟨SClean.Symbolic.update values.source rt.toNat (SClean.Symbolic.atom 2 index 0),values.target⟩ := by
  unfold Symbolic.step at checked
  rw [source,target] at checked
  exact (Option.some.inj checked).symm

#print axioms retained
end STune.Split.Memory.SymbolicMemory
