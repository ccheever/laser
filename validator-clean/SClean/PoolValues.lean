import SClean.JointRows

/-!
[inferred] Pool symbolic names retain their actual relocated base addresses
through every fresh valuation extension. The pool-address checker proves a
shared offset expression, not its bounds; an actual named-pool permission is
still required before applying byte equality.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the exact address meaning and expose the remaining pool-bound premise.
-/
namespace SClean.PoolValues
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure Bases (environment : Environment) (sourcePool targetPool : Addr) : Prop where
  source : environment ⟨3,0,0⟩ = sourcePool
  target : environment ⟨4,0,0⟩ = targetPool

theorem initial (frame sourcePool targetPool : Addr) (source target : Arm64.State) :
    Bases (ValueInterpretation.initialEnvironment frame sourcePool targetPool source target) sourcePool targetPool := ⟨rfl,rfl⟩

theorem extend (environment : Environment) (sourcePool targetPool : Addr) (index : Nat) (new : Environment)
    (bases : Bases environment sourcePool targetPool) : Bases (Interpretation.extend environment index new) sourcePool targetPool := by
  constructor
  · change (Term.input ⟨3,0,0⟩).eval (Interpretation.extend environment index new) = sourcePool
    rw [old_eval environment index new _ (input_stable index ⟨3,0,0⟩ (Or.inl (by decide)))]
    exact bases.source
  · change (Term.input ⟨4,0,0⟩).eval (Interpretation.extend environment index new) = targetPool
    rw [old_eval environment index new _ (input_stable index ⟨4,0,0⟩ (Or.inl (by decide)))]
    exact bases.target

theorem add (a b c d : Addr) : Operation.eval (.add .x64 false false) a b c d = a+b := by
  simp [Operation.eval,Arm64.Width.bits,Arm64.addWithCarry,BitVec.setWidth_add,BitVec.setWidth_setWidth_of_le]

theorem address (environment : Environment) (sourcePool targetPool : Addr) (left right : Term)
    (bases : Bases environment sourcePool targetPool) (checked : Symbolic.poolAddress left right = true) :
    ∃ offset : Addr, left.eval environment = sourcePool+offset ∧ right.eval environment = targetPool+offset := by
  unfold Symbolic.poolAddress at checked
  split at checked
  · rename_i sourceBase sourceIndex sourceC sourceD targetBase targetIndex targetC targetD
    simp only [Bool.and_eq_true,Symbolic.same,decide_eq_true_eq] at checked
    obtain ⟨⟨leftBase,rightBase⟩,sameIndex⟩ := checked
    subst sourceBase
    subst targetBase
    subst targetIndex
    refine ⟨sourceIndex.eval environment,?_,?_⟩
    · simpa only [Term.eval,Symbolic.atom,bases.source] using add sourcePool (sourceIndex.eval environment) (sourceC.eval environment) (sourceD.eval environment)
    · simpa only [Term.eval,Symbolic.atom,bases.target] using add targetPool (sourceIndex.eval environment) (targetC.eval environment) (targetD.eval environment)
  · contradiction

#print axioms address
end SClean.PoolValues
