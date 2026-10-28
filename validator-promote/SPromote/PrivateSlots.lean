import SPromote.PrivateRewrite
import SPromote.LinkSlots

/-!
[inferred] Retained homes stay fixed in every context and ordinary private
copies cannot target protected link cells.
-- @ref LLP 0002.003#118-s4-the-route — derive private-cell classes from checked operand shapes.
-/
namespace SPromote.PrivateSlots
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem context_fixed (context location : Nat) (fixed : Static.plan location = location) : Context.plan context location = location := by
  unfold Context.plan
  split
  · rfl
  · dsimp only
    split
    · exact fixed
    · rfl

theorem ordinary_not_link (position : Nat) (row : Context.Row) (load : Bool) (register : Fin 31) (slot : Fin 3238)
    (ordinary : register.val ≠ 30)
    (valid : Checked.RowValid position row (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))) :
    8*slot.val ∉ Context.links := by
  have checked := valid.privateForm
  have small : 8*slot.val < 2^64 := by have := slot.isLt; omega
  change (decide (Arm64.Size.x = Arm64.Size.x) && decide ((BitVec.ofNat 64 (8*slot.val)).toNat%8 = 0) &&
    decide ((BitVec.ofNat 64 (8*slot.val)).toNat+8 ≤ 25904) &&
    decide (((Recipe.reg register).toNat = 30) = ((BitVec.ofNat 64 (8*slot.val)).toNat ∈ Context.links))) = true at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq,Recipe.reg_toNat,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small] at checked
  exact fun member => ordinary (checked.2.mpr member)

theorem unprotected (position : Nat) (row : Context.Row) (load : Bool) (register : Fin 31) (slot : Fin 3238)
    (ordinary : register.val ≠ 30)
    (valid : Checked.RowValid position row (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))) :
    OriginShape.allowed (ScalarMachine.slotName slot) = false := by
  have notLink := ordinary_not_link position row load register slot ordinary valid
  simp [OriginShape.allowed,ScalarMachine.slotName,notLink,show 100000+8*slot.val ≠ 30 by omega]

theorem expected (load : Bool) (register : Fin 31) (slot : Fin 3238)
    (fixed : Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot) :
    TargetCheck.expected (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) =
      .memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val))) := by
  have small : 8*slot.val < 2^64 := by have := slot.isLt; omega
  change (if Static.plan (100000+(BitVec.ofNat 64 (8*slot.val)).toNat) ≠
      100000+(BitVec.ofNat 64 (8*slot.val)).toNat then _ else _) = _
  rw [show (BitVec.ofNat 64 (8*slot.val)).toNat = 8*slot.val by simp [BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]]
  change (if Static.plan (ScalarMachine.slotName slot) ≠ ScalarMachine.slotName slot then _ else _) = _
  rw [if_neg (fun moved => moved fixed)]

theorem main (context index position : Nat) (raw : Static.Row) (load : Bool) (register : Fin 31) (slot : Fin 3238)
    (checked : Sequential.Checks position raw context index
      (.memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) )
    (fixed : Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot) :
    Target.instructionAt (Target.point index) = .memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val))) := by
  have rewritten := RewriteSound.main raw _ checked.rewrite
  rw [checked.rawIndex,checked.empty,List.length_nil,Nat.add_zero,expected load register slot fixed] at rewritten
  exact rewritten

#print axioms main
end SPromote.PrivateSlots
