import SShape.Split.Control.History
import SShape.Split.Control.Locations

/-! [inferred] A located finite source segment must be the corresponding
prefix of any returning located source trace. This permits looking ahead for
newline read provenance without assuming any target row.
-- @ref LLP 0002.003#34-producers — identify local replay with the actual source list.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem segment_prefix (run : Run) (segment instructions : List Instr) (source : FragmentV1Machine.State)
    (entry : source.entry = (Reference.state run.a run.target).entry)
    (segmentLocated : Word.Located STune.tunedImage segment source)
    (located : Word.Located STune.tunedImage instructions source)
    (returned : (Word.execute instructions source).machine.pc = run.target.entry.machine.x 30) :
    ∃ tail, instructions = segment++tail := by
  induction segment generalizing instructions source with
  | nil => exact ⟨instructions,rfl⟩
  | cons first rest ih =>
    cases instructions with
    | nil => exact False.elim (host_unlocated run source entry returned first segmentLocated.1)
    | cons actual tail =>
      have equal := SPromote.LinearUpgrade.instruction_unique STune.tunedImage source first actual
        (by rw [STune.DecodeFacts.instruction_count]; decide) segmentLocated.1 located.1
      subst actual
      obtain ⟨remaining,same⟩ := ih tail (Word.exec first source) entry segmentLocated.2 located.2 returned
      exact ⟨remaining,congrArg (List.cons first) same⟩

 def History.after {run instructions source} (history : History run instructions source)
    (segment tail : List Instr) (split : instructions = segment++tail) :
    History run tail (Word.execute segment source) := {
  head := history.head++segment
  split := history.split.trans ((congrArg (fun code => history.head++code) split).trans (List.append_assoc ..).symm)
  atState := by rw [Word.execute_append,←history.atState] }

end SShape.Split.Control
