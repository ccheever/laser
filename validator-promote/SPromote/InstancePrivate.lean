import SPromote.PrivateRewrite
import SPromote.PrivateLoadBoundary
import SPromote.PrivateStoreBoundary
import SPromote.ShapeWrites

/-!
[inferred] Instantiate promoted private steps using actual checked source rows.
-- @ref LLP 0002.003#118-s4-the-route — remove finite metadata premises from executable private-home promotion.
-/
namespace SPromote.InstancePrivate
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem load (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (destination allocated : Fin 31) (slot : Fin 3238)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
    (ordinary : destination.val ≠ 30) (assigned : Static.plan (ScalarMachine.slotName slot) = allocated.val)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Target.instructionAt (Target.point index)) target) := by
  obtain ⟨position,raw,checked⟩ := Sequential.checked context index _ contextBound lower upper actual rfl related.reachable related.linkReachable
  have shape := ShapeSound.valid raw _ checked.sourceShape
  have writes := ShapeWrites.load destination .x 6 (.offset (BitVec.ofNat 64 (8*slot.val))) _ checked.rawShape
  have noBase : destination ≠ 6 := by
    intro same
    have value : destination.val = (6 : Nat) := by rw [same]; rfl
    apply shape.noBase
    simpa only [value] using writes
  have no18 : destination ≠ 18 := by
    intro same
    apply shape.noReserved18
    simpa only [show destination.val = 18 from congrArg (fun register : Fin 31 => register.val) same] using writes
  have notCall := checked.notCall
  have no29 : destination ≠ 29 := by
    intro same
    apply shape.noReserved29 notCall
    simpa only [show destination.val = 29 from congrArg (fun register : Fin 31 => register.val) same] using writes
  have slotPlan : Context.plan context (ScalarMachine.slotName slot) = allocated.val := by
    rw [←checked.rowContext,PrivateRewrite.context_plan position _ true destination slot ordinary checked.valid]
    exact assigned
  have step := PrivateLoadBoundary.execute frame code host context index source target destination allocated slot
    position (Context.rowAt context index) raw rfl checked.rowContext checked.valid ordinary noBase no18 no29 slotPlan
    checked.rawShape checked.constantEdge checked.linkEdge checked.names checked.next checked.point nowrap related
  rw [actual,PrivateRewrite.main context index position raw true destination allocated slot checked assigned]
  exact step

theorem store (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (input allocated : Fin 31) (slot : Fin 3238)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .memory false .x (Recipe.reg input) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
    (ordinary : input.val ≠ 30) (assigned : Static.plan (ScalarMachine.slotName slot) = allocated.val)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Target.instructionAt (Target.point index)) target) := by
  obtain ⟨position,raw,checked⟩ := Sequential.checked context index _ contextBound lower upper actual rfl related.reachable related.linkReachable
  have slotPlan : Context.plan context (ScalarMachine.slotName slot) = allocated.val := by
    rw [←checked.rowContext,PrivateRewrite.context_plan position _ false input slot ordinary checked.valid]
    exact assigned
  have step := PrivateStoreBoundary.execute frame code host context index source target input allocated slot
    position (Context.rowAt context index) raw rfl checked.rowContext checked.valid ordinary slotPlan
    checked.rawShape checked.constantEdge checked.linkEdge checked.names checked.next checked.point nowrap related
  rw [actual,PrivateRewrite.main context index position raw false input allocated slot checked assigned]
  exact step

#print axioms load
#print axioms store
end SPromote.InstancePrivate
