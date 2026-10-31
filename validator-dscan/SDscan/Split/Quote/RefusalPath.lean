import SDscan.Split.Quote.FramePath
import SDscan.Split.Quote.SourceRefusal

/-! [inferred] The whole frame-only exhausted continuation is fetched from
the exact target image. Its initialized frame accesses come from the same
real source continuation through the frame-path permission transfer.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — certify the complete 3719-to-761 target continuation.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem refusal_recovery_path (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3719))
    (openQuote : state.machine.x 21 = 0#64)
    (saved : state.machine.mem.readLE (state.machine.x 6+0x49f0) 8 =
      state.entry.input.imageBase+BitVec.ofNat 64 (4*738))
    (safe : Word.Safe (refusal++recovery) state) : TargetPath (refusal++recovery) state := by
  rw [Word.safe_append] at safe
  have first : TargetPath refusal state := by
    apply atCode_target_path refusalIds refusal state runtime refusal_source_words (refusal_atCode state pc openQuote) safe.1
    have checked : refusalIds.all (fun i => decide (i < 4359 ∧ i ≠ 3669)) = true := by decide +kernel
    intro i member
    exact of_decide_eq_true (List.all_eq_true.mp checked i member)
  let r := Word.execute refusal state
  have rPC : r.machine.pc = r.entry.input.imageBase+BitVec.ofNat 64 (4*738) := by
    change (execList refusal state.machine).pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*738)
    rw [refusal_saved_lr state.machine openQuote]
    exact saved
  have status : r.machine.mem.readLE (r.machine.x 6+0x47e8) 8 = 5#64 := by
    rw [show r.machine = execList refusal state.machine from Word.execute_machine _ _]
    exact refusal_status_slot state.machine openQuote
  have last : TargetPath recovery r := by
    apply atCode_target_path recoveryIds recovery r (first.runtime _ _ runtime) recovery_source_words (recovery_atCode r rPC status) safe.2
    have checked : recoveryIds.all (fun i => decide (i < 4359 ∧ i ≠ 3669)) = true := by decide +kernel
    intro i member
    exact of_decide_eq_true (List.all_eq_true.mp checked i member)
  exact first.append _ _ state last

#print axioms refusal_recovery_path
end SDscan.Split.Quote
