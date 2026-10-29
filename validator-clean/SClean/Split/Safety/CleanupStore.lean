import SClean.StoreDemand
import SClean.JointValues
import SClean.PoolValues
import SClean.UnknownDemand

/-!
[inferred] Local variant of SClean.JointStore.interpret: the actual common store preserves the two-sided live interpretation,
including arbitrary overlapping private words. Shared reset names require
word equality only where both sides demand that word; dead names stay separate.
This is a value theorem. Named access safety and link-word noninterference
remain separate obligations of the complete machine simulation.
-- @ref LLP 0002.003#34-producers — justify conservative aliasing-store resets under actual live demand.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem cleanup_store_interpret (sourceRow targetRow : Demand.Row) (values : Symbolic.Pair) (environment : Environment) (index : Nat)
    (stable : StepStability.Pair index values) (frame : Addr) (source target : Arm64.State)
    (related : JointRows.Related sourceRow.live targetRow.live values environment frame source target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr) (scalar : size ≠ .q)
    (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (addressEqual : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (valueEqual : Symbolic.same (values.source input.val) (values.target input.val) = true)
    (shared : sourceRow.out.all (fun q => if 100000 ≤ q then Symbolic.same (values.source q) (values.target q) else true) = true) :
    let left := Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source
    let right := Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target
    ∃ nextEnvironment, JointRows.Related sourceRow.out targetRow.out
      ⟨StoreInterpretation.reset false index sourceRow.out values.source,StoreInterpretation.reset true index sourceRow.out values.target⟩
      nextEnvironment frame left right ∧
      ∀ sourcePool targetPool, PoolValues.Bases environment sourcePool targetPool → PoolValues.Bases nextEnvironment sourcePool targetPool := by
  intro left right
  have sourceNeeds := UnknownDemand.store sourceRow size input base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.store targetRow size input base offset nonframe ordinary targetEffects
  have sameAddress := JointValues.register sourceRow.live targetRow.live values environment frame source target related base sourceNeeds.1 targetNeeds.1 addressEqual
  have sameValue := JointValues.register sourceRow.live targetRow.live values environment frame source target related input sourceNeeds.2.1 targetNeeds.2.1 valueEqual
  have equal : ∀ q ∈ sourceRow.out, q ∈ targetRow.out → valid q = true → 100000 ≤ q → view frame left q = view frame right q := by
    intro q sourceMember targetMember allowed privateWord
    have names := List.all_eq_true.mp shared q sourceMember
    rw [if_pos privateWord] at names
    have before := JointValues.location sourceRow.live targetRow.live values environment frame source target related q
      (sourceNeeds.2.2 q sourceMember) (targetNeeds.2.2 q targetMember) allowed names
    exact StoreInterpretation.word_equal frame source target size input base offset scalar sameAddress sameValue q privateWord allowed before
  have smallLeft : ∀ q, q < 100000 → view frame left q = view frame source q := by
    intro q bound
    dsimp only [left]
    rw [Recipe.store_offset source size input base offset scalar]
    exact StoreInterpretation.small_view frame source _ _ q bound
  have smallRight : ∀ q, q < 100000 → view frame right q = view frame target q := by
    intro q bound
    dsimp only [right]
    rw [Recipe.store_offset target size input base offset scalar]
    exact StoreInterpretation.small_view frame target _ _ q bound
  refine ⟨Interpretation.extend environment index (StoreInterpretation.environment frame left right),⟨?_,?_⟩,?_⟩
  · exact StoreDemand.represents (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index sourceRow.out frame left right false source left stable.1 related.1
      (fun q member _ => member.elim (fun present => Or.inl (sourceNeeds.2.2 q present)) Or.inr)
      smallLeft (fun _ _ _ _ => rfl) (by intro impossible; cases impossible)
  · apply StoreDemand.represents (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target environment index sourceRow.out frame left right true target right stable.2 related.2
      (fun q member _ => member.elim (fun present => Or.inl (targetNeeds.2.2 q present)) Or.inr)
      smallRight (fun _ _ _ _ => rfl)
    intro _ q sourceMember targetMember allowed privateWord
    have member : q ∈ targetRow.out := targetMember.resolve_right (by omega)
    exact equal q sourceMember member allowed privateWord

  · intro sourcePool targetPool bases
    exact PoolValues.extend environment sourcePool targetPool index (StoreInterpretation.environment frame left right) bases

#print axioms cleanup_store_interpret
end SClean.Split.Safety
