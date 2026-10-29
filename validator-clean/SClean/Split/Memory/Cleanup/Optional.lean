import SClean.JointInterpretation
import SClean.Split.Projection

/-!
[inferred] A removed instruction is a genuine zero-step target transition.
-- @ref LLP 0002.003#34-producers — keep optional execution independent of proof-indexed match expressions.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1

def optionalState (next : Option Arm64.Instr) (target : FragmentV1Machine.State) : FragmentV1Machine.State :=
  match next with | none => target | some instruction => Word.exec instruction target

theorem optionalState_machine (next : Option Arm64.Instr) (target : FragmentV1Machine.State) :
    (optionalState next target).machine = JointInterpretation.optional next target.machine := by cases next <;> rfl

theorem optionalState_entry (next : Option Arm64.Instr) (target : FragmentV1Machine.State) :
    (optionalState next target).entry = target.entry := by cases next <;> rfl

end SClean.Split.Memory.Cleanup
