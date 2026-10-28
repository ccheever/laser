import SPromote.PrivateSlots
import SPromote.LoadRegisters
import SPromote.CopyBoundary
import SPromote.LinkBoundary

/-!
[inferred] Every unchanged direct private access consumes the same concrete
sequential packet. Ordinary scalar data and saved pointers use separate value
relations, while sharing executable framing.
-- @ref LLP 0002.003#118-s4-the-route — instantiate retained private operations at arbitrary actual source sites.
-/
namespace SPromote.InstanceRetained
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem ordinary (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (load : Bool) (register : Fin 31) (slot : Fin 3238)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
    (notLink : register.val ≠ 30) (fixed : Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Target.instructionAt (Target.point index)) target) := by
  obtain ⟨position,raw,checked⟩ := Sequential.checked context index _ contextBound lower upper actual
    (by cases load <;> rfl) related.reachable related.linkReachable
  let operation : Copy 3238 := if load then .load register slot else .store register slot
  have instruction : operation.instruction = .memory load .x (Recipe.reg register) 6 (.offset (BitVec.ofNat 64 (8*slot.val))) := by
    cases load <;> rfl
  have small : 8*slot.val < 2^64 := by have := slot.isLt; omega
  have localPlan := PrivateSlots.context_fixed (Context.rowAt context index).context _ fixed
  have placed : Placement.Related (Context.plan context) (Context.rowAt context index).out
      (WordView.view 3238 frame (Word.exec operation.instruction source).machine)
      (WordView.view 3238 frame (Word.exec operation.instruction target).machine) := by
    rw [instruction]
    cases load with
    | false =>
      simpa only [checked.rowContext,Word.exec] using ContextRetained.store position _ frame source.machine target.machine register slot
        checked.valid notLink small related.sourceBase related.targetBase nowrap localPlan
        (by simpa only [checked.rowContext] using related.live)
    | true =>
      simpa only [checked.rowContext,Word.exec] using ContextRetained.load position _ frame source.machine target.machine register slot
        checked.valid notLink small related.sourceBase related.targetBase nowrap localPlan
        (by simpa only [checked.rowContext] using related.live)
  have registerShape : operation.baseSafe ∧ CopyRegisters.Avoids 18 operation ∧ CopyRegisters.Avoids 29 operation := by
    cases load with
    | false => exact ⟨trivial,trivial,trivial⟩
    | true => exact LoadRegisters.excludes position context index raw register .x 6 _ checked
  have unprotected : OriginShape.allowed operation.pair.1 = false := by
    cases load with
    | false => exact PrivateSlots.unprotected position _ false register slot notLink checked.valid
    | true => exact PrivateOrigins.physical_unprotected register notLink
  have preserve (values : Nat → Addr) (state : Arm64.State) (base : state.x 6 = frame)
      (holds : Links.Holds values frame (Links.atRow context index) state) :
      ∀ location tag, Links.after (Links.atRow context index) (Context.rowAt context index) operation.instruction location = some tag →
        Links.view frame (Arm64.exec operation.instruction state) location = values tag := by
    have kept := PrivateOrigins.copy values frame (Links.atRow context index) state operation base nowrap checked.names unprotected holds
    intro location tag known
    rw [instruction,PrivateOrigins.ordinary_after _ _ load register _ notLink] at known
    exact kept location tag known
  have step := CopyBoundary.execute frame code host context index source target operation position _ raw checked.rowContext
    (by simpa only [instruction] using checked.valid) registerShape.1 registerShape.2.1 registerShape.2.2
    (by simpa only [instruction] using checked.rawShape) (by simpa only [instruction] using checked.constantEdge)
    (by simpa only [instruction] using checked.linkEdge) checked.next checked.point nowrap related placed
    (preserve _ source.machine related.sourceBase related.sourceLinks)
    (preserve _ target.machine related.targetBase related.targetLinks)
  rw [actual,PrivateSlots.main context index position raw load register slot checked fixed]
  simpa only [instruction] using step

theorem link (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (load : Bool) (slot : Fin 3238)
    (contextBound : context < Context.frames.size)
    (lower : (Context.frame context).entry ≤ index) (upper : index < (Context.frame context).stop)
    (actual : Context.sourceInstruction index = .memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host context (index+1)
      (Word.exec (Context.sourceInstruction index) source) (Word.exec (Target.instructionAt (Target.point index)) target) := by
  obtain ⟨position,raw,checked⟩ := Sequential.checked context index _ contextBound lower upper actual
    (by cases load <;> rfl) related.reachable related.linkReachable
  have fixed : Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot :=
    PrivateOrigins.link_fixed (8*slot.val) (LinkSlots.member position _ load slot checked.valid)
  have step := LinkBoundary.execute frame code host context index source target load slot position _ raw rfl checked.rowContext
    checked.valid checked.rawShape checked.constantEdge checked.linkEdge checked.next checked.point nowrap related
  rw [actual,PrivateSlots.main context index position raw load (30 : Fin 31) slot checked fixed]
  exact step

#print axioms ordinary
#print axioms link
end SPromote.InstanceRetained
