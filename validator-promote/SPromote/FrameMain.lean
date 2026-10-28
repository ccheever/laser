import SPromote.FrameSafe
import SPromote.PrivateRewrite
import SPromote.PrivateSlots

/-!
[inferred] A rewritten private main word is either a safe retained frame
copy or a register move with no data accesses.
-- @ref LLP 0002.003#118-s4-the-route — validate real private memory safety after promotion.
-/
namespace SPromote.FrameMain
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem safe (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (load : Bool) (rt : Fin 31) (slot : Fin 3238) (related : Boundary.Related frame code host context index source target)
    (runtime : FrameRuntime.Valid frame target)
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory load .x (Recipe.reg rt) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine,
      FragmentV1Machine.AccessAllowed source event) :
    ∀ event ∈ Lower.accesses
      (TargetCheck.relocated index (Target.point index) (TargetCheck.expected (.memory load .x (Recipe.reg rt) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))))) target.machine,
      FragmentV1Machine.AccessAllowed target event := by
  have name : WordView.valid 3238 (ScalarMachine.slotName slot) = true := by simp [WordView.valid,ScalarMachine.slotName,slot.isLt]
  rcases Names.static_cases (ScalarMachine.slotName slot) name with fixed | color
  · rw [PrivateSlots.expected load rt slot fixed]
    cases load with
    | false => exact FrameRuntime.copy frame target (.store rt slot) runtime related.targetBase trivial
    | true => exact FrameSafe.retained_load frame code host context index source target rt slot related runtime fixed sourceSafe
  · let allocated : Fin 31 := ⟨Static.plan (ScalarMachine.slotName slot),(Names.color_bounds _ color).1⟩
    rw [PrivateRewrite.expected load rt allocated slot rfl]
    cases load <;> intro event member <;> contradiction

#print axioms safe
end SPromote.FrameMain
