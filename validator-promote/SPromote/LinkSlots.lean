import SPromote.ContextRetained
import SPromote.PrivateOrigins

/-!
[inferred] Checked ordinary data names cannot alias saved-link cells.
-- @ref LLP 0002.003#118-s4-the-route — exclude relocated saved pointers from ordinary scalar equality.
-/
namespace SPromote.LinkSlots
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem absent (context location offset : Nat) (named : Context.validName location = true)
    (link : offset ∈ Context.links) : location ≠ 100000+offset ∧ Context.plan context location ≠ 100000+offset := by
  have bad : Context.validName (100000+offset) = false := by
    simp [Context.validName,link,show ¬100000+offset < 30 by omega,
      show 100000+offset ≠ 32 by omega]
  have different : location ≠ 100000+offset := by
    intro same
    rw [same,bad] at named
    contradiction
  refine ⟨different,?_⟩
  rcases Names.context_cases context location (Names.valid_name location named).1 with identity | color
  · simpa only [identity] using different
  · have small := (Names.color_bounds _ color).1
    omega

theorem member (position : Nat) (row : Context.Row) (load : Bool) (slot : Fin 3238)
    (valid : Checked.RowValid position row (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))) :
    8*slot.val ∈ Context.links := by
  have checked := valid.privateForm
  have bound : 8*slot.val < 2^64 := by have := slot.isLt; omega
  change (decide (Arm64.Size.x = Arm64.Size.x) && decide ((BitVec.ofNat 64 (8*slot.val)).toNat%8 = 0) &&
    decide ((BitVec.ofNat 64 (8*slot.val)).toNat+8 ≤ 25904) &&
    decide (((30 : Arm64.Reg).toNat = 30) = ((BitVec.ofNat 64 (8*slot.val)).toNat ∈ Context.links))) = true at checked
  simp only [Bool.and_eq_true,decide_eq_true_eq,BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound] at checked
  exact checked.2.mp rfl

theorem outside (position : Nat) (row : Context.Row) (load : Bool) (slot : Fin 3238)
    (valid : Checked.RowValid position row (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))) :
    ∀ q ∈ row.out, q ≠ ScalarMachine.slotName slot ∧ Context.plan row.context q ≠ ScalarMachine.slotName slot := by
  intro q live
  exact absent row.context q (8*slot.val) (ContextControl.names_out position row _ valid q live)
    (member position row load slot valid)

#print axioms outside
end SPromote.LinkSlots
