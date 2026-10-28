import SPromote.MemoryBoundary
import SPromote.MemoryRewrite
import SPromote.FormsSound
import SPromote.LoadRegisters

/-!
[inferred] A classified indirect source access discharges every remaining
finite premise from the actual source and target rows. The source footprint
is still explicit until the complete source execution supplies it.
-- @ref LLP 0002.003#118-s4-the-route — instantiate the exact unchanged indirect-memory words.
-/
namespace SPromote.InstanceMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (nonframe : rn.val ≠ 6) (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target)
    (classified : AccessClass.Classified frame code Context.proposal.taken ⟨load,source.machine.x rn+offset,size.bytes⟩) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Target.instructionAt (Target.point index)) target) := by
  obtain ⟨position,raw,checked⟩ := Sequential.checked context index _ contextBound lower upper actual
    (by cases load <;> rfl) related.reachable related.linkReachable
  have form := FormsSound.checked index (by have := (FrameKeys.source_bound context contextBound).2; omega)
  rw [actual] at form
  simp only [Forms.check,Bool.and_eq_true,Bool.or_eq_true,decide_eq_true_eq,Recipe.reg_toNat] at form
  have scalar : size ≠ .q := form.1.1.1
  have ordinary : rt.val ≠ 30 := form.2.resolve_left nonframe
  have excludes : load = true → rt ≠ 6 ∧ rt ≠ 18 ∧ rt ≠ 29 := by
    intro loaded
    subst load
    exact LoadRegisters.excludes position context index raw rt size (Recipe.reg rn) (.offset offset) checked
  have step := MemoryBoundary.execute frame code host context index source target load size rt rn offset position _ raw rfl
    checked.rowContext checked.valid nonframe ordinary scalar
    (fun loaded => (excludes loaded).1) (fun loaded => (excludes loaded).2.1) (fun loaded => (excludes loaded).2.2)
    checked.rawShape checked.constantEdge checked.linkEdge checked.names checked.next checked.point nowrap related classified
  rw [actual,MemoryRewrite.main context index position raw load size rt rn offset checked nonframe]
  exact step

#print axioms execute
end SPromote.InstanceMemory
