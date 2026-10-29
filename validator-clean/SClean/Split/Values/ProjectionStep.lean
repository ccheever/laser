import SClean.Split.Values.SourcePosition
import SClean.Split.Values.RowStep

/-!
[inferred] The lane's optional target row is exactly the frozen projection's
zero-or-one literal instruction selection at the actual source coordinate.
-- @ref LLP 0002.003#34-producers — connect local target execution to the shared deterministic projection.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept

theorem projection_step (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (rest : List Arm64.Instr) :
    Word.execute (project (cursor.instruction::rest) source) target =
      Word.execute (project rest cursor.sourceAfter) cursor.targetAfter := by
  have singleton : project [cursor.instruction] source = cursor.next.toList := by
    rw [Cursor.next,(cursor.certificate.row cursor.offset cursor.bound).2]
    simp only [project,cursor_source_index run source target cursor]
    cases retained : Position.kept (cursor.block.start+cursor.offset) <;> rfl
  have splitList : cursor.instruction::rest = [cursor.instruction]++rest := rfl
  rw [splitList,project_append,Word.execute_append,singleton]
  have actual : Word.execute cursor.next.toList target = cursor.targetAfter := by
    change Word.execute cursor.next.toList target = optionalExec cursor.next target
    cases cursor.next <;> rfl
  rw [actual]
  rfl

#print axioms projection_step
end SClean.Split.Values
