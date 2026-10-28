import SPromote.InstanceRetained
import SPromote.InstancePrivate
import SPromote.FormsSound
import SPromote.SuccessorBounds

/-!
[inferred] Checked direct frame operands normalize to bounded aligned words;
then retained, promoted and saved-link cases are exhaustive.
-- @ref LLP 0002.003#118-s4-the-route — normalize actual machine operands before choosing a private-home proof case.
-/
namespace SPromote.PrivateForm
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem register (r : Arm64.Reg) (bound : r.toNat < 31) : r = Recipe.reg ⟨r.toNat,bound⟩ := by
  apply BitVec.eq_of_toNat_eq
  simp only [Recipe.reg_toNat]

theorem offset (position : Nat) (row : Context.Row) (load : Bool) (size : Arm64.Size) (rt : Arm64.Reg) (offset : Addr)
    (valid : Checked.RowValid position row (.memory load size rt 6 (.offset offset))) :
    size = .x ∧ ∃ slot : Fin 3238, offset = BitVec.ofNat 64 (8*slot.val) := by
  have check := valid.privateForm
  change (decide (size = .x) && decide (offset.toNat%8 = 0) && decide (offset.toNat+8 ≤ 25904) && _) = true at check
  simp only [Bool.and_eq_true,decide_eq_true_eq] at check
  refine ⟨check.1.1.1,?_⟩
  let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
  have value : 8*slot.val = offset.toNat := by dsimp [slot]; omega
  refine ⟨slot,?_⟩
  rw [value]
  simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq]

theorem execute (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt : Fin 31) (offset : Addr)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .memory load size (Recipe.reg rt) 6 (.offset offset))
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    SuccessorBounds.Valid context (index+1) ∧
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Target.instructionAt (Target.point index)) target) := by
  obtain ⟨position,raw,checked⟩ := Sequential.checked context index _ contextBound lower upper actual
    (by cases load <;> rfl) related.reachable related.linkReachable
  have bounds := SuccessorBounds.checked _ checked.valid.edge context (index+1) checked.next
  obtain ⟨word,slot,offsetEq⟩ := PrivateForm.offset position _ load size (Recipe.reg rt) offset checked.valid
  subst size
  subst offset
  refine ⟨bounds,?_⟩
  by_cases link : rt.val = 30
  · have register : Recipe.reg rt = (30 : Arm64.Reg) := by
      apply BitVec.eq_of_toNat_eq
      rw [Recipe.reg_toNat,show (30 : Arm64.Reg).toNat = (30 : Nat) from rfl]
      exact link
    have actual : Context.sourceInstruction index = .memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))) := by
      simpa only [register] using actual
    exact InstanceRetained.link frame code host context index source target load slot contextBound lower upper actual nowrap related
  · have validName : WordView.valid 3238 (ScalarMachine.slotName slot) = true := by simp [WordView.valid,ScalarMachine.slotName,slot.isLt]
    rcases Names.static_cases (ScalarMachine.slotName slot) validName with fixed | color
    · exact InstanceRetained.ordinary frame code host context index source target load rt slot contextBound lower upper actual link fixed nowrap related
    · let allocated : Fin 31 := ⟨Static.plan (ScalarMachine.slotName slot),(Names.color_bounds _ color).1⟩
      cases load with
      | false => exact InstancePrivate.store frame code host context index source target rt allocated slot contextBound lower upper actual link rfl nowrap related
      | true => exact InstancePrivate.load frame code host context index source target rt allocated slot contextBound lower upper actual link rfl nowrap related

#print axioms execute
end SPromote.PrivateForm
