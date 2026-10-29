import SClean.Split.Safety.PoolPolicyComplete
import SClean.Split.Safety.AccessFacts

/-!
[inferred] Policy acceptance identifies which semantic read rule applies.
It establishes no numerical pool bound; AccessFacts supplies that separately.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — separate symbolic site selection from actual access geometry.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem source_pool_operands (index : Nat) (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (actual : Position.source index = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
    (atPool : index = 4996) : size = .b ∧ offset = 0 := by
  have site : Position.source 4996 = .memory true .b 0 0 (.offset 0) := by decide +kernel
  rw [atPool] at actual
  have same := actual.symm.trans site
  constructor
  · exact congrArg (fun instruction => match instruction with | .memory _ size _ _ _ => size | _ => .b) same
  · exact congrArg (fun instruction => match instruction with | .memory _ _ _ _ (.offset offset) => offset | _ => 0) same

theorem pool_policy_common (index : Nat) (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (values : Symbolic.Pair) (nonframe : base.val ≠ 6) (notPool : index ≠ 4996)
    (policy : poolPolicy index (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) values = true)
    (allowed : (Symbolic.same (values.source base.val) (values.target base.val) ||
      (true && decide (size = .b) && decide (offset = 0) &&
        Symbolic.poolAddress (values.source base.val) (values.target base.val))) = true) :
    Symbolic.same (values.source base.val) (values.target base.val) = true := by
  by_cases byte : size = .b
  · subst size
    by_cases zero : offset = 0
    · subst offset
      have baseDifferent : Recipe.reg base ≠ (6 : Arm64.Reg) := by
        intro same
        have numeric := congrArg BitVec.toNat same
        rw [Recipe.reg_toNat] at numeric
        exact nonframe numeric
      have shapeFalse : Symbolic.poolAddress (values.source base.val) (values.target base.val) = false := by
        unfold poolPolicy at policy
        dsimp only at policy
        rw [if_pos (show Recipe.reg base ≠ (6 : Arm64.Reg) ∧ (0 : Addr) = 0 from ⟨baseDifferent,rfl⟩),if_neg notPool] at policy
        simpa only [Recipe.reg_toNat,Bool.not_eq_true'] using policy
      simpa only [shapeFalse,Bool.and_false,Bool.or_false] using allowed
    · simpa only [zero,decide_false,Bool.and_false,Bool.false_and,Bool.or_false] using allowed
  · simpa only [byte,decide_false,Bool.and_false,Bool.false_and,Bool.or_false] using allowed

theorem pool_policy_pool (index : Nat) (destination base : Fin 31) (values : Symbolic.Pair)
    (nonframe : base.val ≠ 6) (atPool : index = 4996)
    (policy : poolPolicy index (.memory true .b (Recipe.reg destination) (Recipe.reg base) (.offset 0)) values = true) :
    Symbolic.poolAddress (values.source base.val) (values.target base.val) = true := by
  have baseDifferent : Recipe.reg base ≠ (6 : Arm64.Reg) := by
    intro same
    have numeric := congrArg BitVec.toNat same
    rw [Recipe.reg_toNat] at numeric
    exact nonframe numeric
  unfold poolPolicy at policy
  dsimp only at policy
  rw [if_pos (show Recipe.reg base ≠ (6 : Arm64.Reg) ∧ (0 : Addr) = 0 from ⟨baseDifferent,rfl⟩),if_pos atPool] at policy
  simpa only [Recipe.reg_toNat] using policy

end SClean.Split.Safety
