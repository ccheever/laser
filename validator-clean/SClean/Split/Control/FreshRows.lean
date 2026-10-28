import SClean.Split.Control.Invariant
import SClean.JointLoad
import SClean.JointStore

/-!
[inferred] Local versions of the fresh-name rules additionally retain the
fixed pool-base meanings. Their extensions are explicit; existence of some
interpretation environment alone would not retain those two meanings.
-- @ref LLP 0002.003#34-producers — preserve relocated pointer meanings through real loads and aliasing stores.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal SPromote.Context.proposal SPromote.Target.bundle bundle

theorem load_retained_meaning (run : Run) (sourceRow targetRow : Demand.Row)
    (values : Symbolic.Pair) (index : Nat) (stable : StepStability.Pair index values)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (reads : destination.val ∈ targetRow.out → ∀ placement,
      LoadInterpretation.value (sources placement).machine size base offset = LoadInterpretation.value target.machine size base offset) :
    Meaning run sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),
        Symbolic.update values.target destination.val (Symbolic.atom 2 index 0)⟩
      (fun placement => Word.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) (sources placement))
      (Word.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target) := by
  intro placement
  obtain ⟨environment,related,bases⟩ := meaning placement
  let new : Environment := fun _ => LoadInterpretation.value (sources placement).machine size base offset
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.load targetRow size destination base offset nonframe ordinary targetEffects
  refine ⟨extend environment index new,⟨?_,?_⟩,PoolValues.extend _ _ _ index new bases⟩
  · exact LoadDemand.load (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index stable.1 run.a.frames (sources placement).machine related.1
      size destination base offset scalar new
      (fun q member different => member.elim (fun present => Or.inl (sourceNeeds.2.1 q present different)) Or.inr)
      (fun _ => rfl)
  · apply LoadDemand.load (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target environment index stable.2 run.a.frames target.machine related.2
      size destination base offset scalar new
      (fun q member different => member.elim (fun present => Or.inl (targetNeeds.2.1 q present different)) Or.inr)
    intro member
    exact reads (member.resolve_right (by have := destination.isLt; omega)) placement

theorem load_deleted_meaning (run : Run) (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values : Symbolic.Pair) (index : Nat) (stable : StepStability.Pair index values)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow none = true) :
    Meaning run sourceRow.out targetRow.out
      ⟨Symbolic.update values.source destination.val (Symbolic.atom 2 index 0),values.target⟩
      (fun placement => Word.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) (sources placement)) target := by
  intro placement
  obtain ⟨environment,related,bases⟩ := meaning placement
  let new : Environment := fun _ => LoadInterpretation.value (sources placement).machine size base offset
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetCarry := (TargetDemandSound.carried_none sourceRow nextDemand targetRow targetDemand).2
  refine ⟨extend environment index new,⟨?_,?_⟩,PoolValues.extend _ _ _ index new bases⟩
  · exact LoadDemand.load (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index stable.1 run.a.frames (sources placement).machine related.1
      size destination base offset scalar new
      (fun q member different => member.elim (fun present => Or.inl (sourceNeeds.2.1 q present different)) Or.inr)
      (fun _ => rfl)
  · apply LoadInterpretation.preserve (fun q => q ∈ targetRow.out ∨ q = 33) values.target environment index stable.2 run.a.frames target.machine ?_ new
    intro q member allowed
    exact related.2 q (member.elim (fun present => Or.inl (targetCarry q present)) Or.inr) allowed

theorem store_meaning (run : Run) (sourceRow targetRow : Demand.Row)
    (values : Symbolic.Pair) (index : Nat) (stable : StepStability.Pair index values)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (targetEffects : DemandSound.CheckedEffects targetRow (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (addressEqual : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (valueEqual : Symbolic.same (values.source input.val) (values.target input.val) = true)
    (shared : sourceRow.out.all (fun q => if 100000 ≤ q then Symbolic.same (values.source q) (values.target q) else true) = true) :
    Meaning run sourceRow.out targetRow.out
      ⟨StoreInterpretation.reset false index sourceRow.out values.source,StoreInterpretation.reset true index sourceRow.out values.target⟩
      (fun placement => Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) (sources placement))
      (Word.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target) := by
  intro placement
  obtain ⟨environment,related,bases⟩ := meaning placement
  let source := (sources placement).machine
  let left := Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source
  let right := Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target.machine
  have sourceNeeds := UnknownDemand.store sourceRow size input base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.store targetRow size input base offset nonframe ordinary targetEffects
  have sameAddress := JointValues.register sourceRow.live targetRow.live values environment run.a.frames source target.machine related base sourceNeeds.1 targetNeeds.1 addressEqual
  have sameValue := JointValues.register sourceRow.live targetRow.live values environment run.a.frames source target.machine related input sourceNeeds.2.1 targetNeeds.2.1 valueEqual
  have equal : ∀ q ∈ sourceRow.out, q ∈ targetRow.out → valid q = true → 100000 ≤ q →
      view run.a.frames left q = view run.a.frames right q := by
    intro q sourceMember targetMember allowed privateWord
    have names := List.all_eq_true.mp shared q sourceMember
    rw [if_pos privateWord] at names
    have before := JointValues.location sourceRow.live targetRow.live values environment run.a.frames source target.machine related q
      (sourceNeeds.2.2 q sourceMember) (targetNeeds.2.2 q targetMember) allowed names
    exact StoreInterpretation.word_equal run.a.frames source target.machine size input base offset scalar sameAddress sameValue q privateWord allowed before
  have smallLeft : ∀ q, q < 100000 → view run.a.frames left q = view run.a.frames source q := by
    intro q bound
    dsimp only [left]
    rw [Recipe.store_offset source size input base offset scalar]
    exact StoreInterpretation.small_view run.a.frames source _ _ q bound
  have smallRight : ∀ q, q < 100000 → view run.a.frames right q = view run.a.frames target.machine q := by
    intro q bound
    dsimp only [right]
    rw [Recipe.store_offset target.machine size input base offset scalar]
    exact StoreInterpretation.small_view run.a.frames target.machine _ _ q bound
  let new := StoreInterpretation.environment run.a.frames left right
  refine ⟨extend environment index new,⟨?_,?_⟩,PoolValues.extend _ _ _ index new bases⟩
  · exact StoreDemand.represents (fun q => q ∈ sourceRow.live ∨ q = 33) (fun q => q ∈ sourceRow.out ∨ q = 33)
      values.source environment index sourceRow.out run.a.frames left right false source left stable.1 related.1
      (fun q member _ => member.elim (fun present => Or.inl (sourceNeeds.2.2 q present)) Or.inr)
      smallLeft (fun _ _ _ _ => rfl) (by intro impossible; cases impossible)
  · apply StoreDemand.represents (fun q => q ∈ targetRow.live ∨ q = 33) (fun q => q ∈ targetRow.out ∨ q = 33)
      values.target environment index sourceRow.out run.a.frames left right true target.machine right stable.2 related.2
      (fun q member _ => member.elim (fun present => Or.inl (targetNeeds.2.2 q present)) Or.inr)
      smallRight (fun _ _ _ _ => rfl)
    intro _ q sourceMember targetMember allowed privateWord
    exact equal q sourceMember (targetMember.resolve_right (by omega)) allowed privateWord

#print axioms load_retained_meaning
#print axioms load_deleted_meaning
#print axioms store_meaning
end SClean.Split.Control
