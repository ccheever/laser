import SPromote.Sequential
import SPromote.ContextPrivate

/-!
[inferred] Checked private rewrites select the same active color as the
machine proof, and the exact target word is the proposed register move.
-- @ref LLP 0002.003#118-s4-the-route — bind generic promotion steps to actual target instructions.
-/
namespace SPromote.PrivateRewrite
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem context_plan (position : Nat) (row : Context.Row) (load : Bool) (register : Fin 31) (slot : Fin 3238)
    (ordinary : register.val ≠ 30)
    (valid : Checked.RowValid position row (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))) :
    Context.plan row.context (ScalarMachine.slotName slot) = Static.plan (ScalarMachine.slotName slot) := by
  have checked := valid.rewrite
  have small : 8*slot.val < 2^64 := by have := slot.isLt; omega
  change (if (Recipe.reg register).toNat = 30 then _ else
    decide (Context.plan row.context (100000+(BitVec.ofNat 64 (8*slot.val)).toNat) =
      Static.plan (100000+(BitVec.ofNat 64 (8*slot.val)).toNat))) = true at checked
  rw [Recipe.reg_toNat,if_neg ordinary] at checked
  simpa only [decide_eq_true_eq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small,ScalarMachine.slotName] using checked

theorem expected (load : Bool) (register allocated : Fin 31) (slot : Fin 3238)
    (assigned : Static.plan (ScalarMachine.slotName slot) = allocated.val) :
    TargetCheck.expected (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) =
      if load then Recipe.move register allocated else Recipe.move allocated register := by
  have small : 8*slot.val < 2^64 := by have := slot.isLt; omega
  have moved : Static.plan (ScalarMachine.slotName slot) ≠ ScalarMachine.slotName slot := by
    rw [assigned]
    have := allocated.isLt
    simp only [ScalarMachine.slotName]
    omega
  change (if Static.plan (100000+(BitVec.ofNat 64 (8*slot.val)).toNat) ≠
      100000+(BitVec.ofNat 64 (8*slot.val)).toNat then _ else _) = _
  rw [show (BitVec.ofNat 64 (8*slot.val)).toNat = 8*slot.val by simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]]
  change (if Static.plan (ScalarMachine.slotName slot) ≠ ScalarMachine.slotName slot then _ else _) = _
  rw [if_pos moved]
  have assigned := assigned
  simp only [ScalarMachine.slotName] at assigned
  rw [assigned]
  cases load <;> rfl

theorem main (context index position : Nat) (raw : Static.Row) (load : Bool) (register allocated : Fin 31) (slot : Fin 3238)
    (checked : Sequential.Checks position raw context index
      (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) )
    (assigned : Static.plan (ScalarMachine.slotName slot) = allocated.val) :
    Target.instructionAt (Target.point index) = if load then Recipe.move register allocated else Recipe.move allocated register := by
  have rewritten := RewriteSound.main raw _ checked.rewrite
  rw [checked.rawIndex,checked.empty,List.length_nil,Nat.add_zero,expected load register allocated slot assigned] at rewritten
  cases load <;> exact rewritten

#print axioms main
end SPromote.PrivateRewrite
