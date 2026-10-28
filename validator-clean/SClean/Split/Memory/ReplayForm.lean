import SClean.Split.Memory.ReplayFormFacts
import SClean.InstructionRows

/-!
[inferred] Replay classifies the actual source, including its unique
pool-pointer corridor and the absence of ordinary reads of relocated LR.
-- @ref LLP 0002.003#34-producers — check source relocation side conditions on literal instructions.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem form_checked (index : Nat) (bound : index < 8985) : form index (Position.source index) = true := by
  have chunks := Array.all_eq_true.mp forms (index/64) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range] at chunks
  have row := Array.all_eq_true.mp chunks (index%64) (by simp only [Array.size_range]; omega)
  rw [Array.getElem_range] at row
  simpa only [show 64*(index/64)+index%64 = index by omega] using row

theorem corridor_instruction (index : Nat) (lower : 4994 ≤ index) (upper : index ≤ 5000) :
    Position.source index = corridor[index-4994]?.getD (.branch false 0) := by
  have checked := form_checked index (by omega)
  have corridorRange : 4994 ≤ index ∧ index ≤ 5000 := ⟨lower,upper⟩
  simpa [form,lower,upper] using checked

theorem pure_action (instruction : Arm64.Instr)
    (supported : SPromote.PureSound.supported instruction = true) :
    ∃ action, Scalar.compile instruction PureForms.zeroValues = some action := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported
  all_goals first | contradiction | exact ⟨_,rfl⟩

theorem pure_effects (instruction : Arm64.Instr)
    (supported : SPromote.PureSound.supported instruction = true) :
    ∃ summary, SPromote.Static.effects instruction = some summary := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported
  all_goals first | contradiction | exact ⟨_,rfl⟩

theorem pure_no_link (index : Nat) (bound : index < 8985) (summary : SPromote.Static.Effects)
    (supported : SPromote.PureSound.supported (Position.source index) = true)
    (effects : SPromote.Static.effects (Position.source index) = some summary) :
    30 ∉ summary.uses ∧ 30 ∉ summary.definitions := by
  obtain ⟨action,compiled⟩ := pure_action (Position.source index) supported
  exact PureForms.no_link _ _ action summary compiled effects (InstructionRows.source_form index bound)

#print axioms form_checked
#print axioms pure_no_link
end SClean.Split.Memory.Replay
