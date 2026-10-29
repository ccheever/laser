import SClean.Split.Values.Cursor
import SClean.Split.Values.PathUnique

/-!
[inferred] Determinism identifies the current path instruction with the
literal block row. Fresh placement also separates every source coordinate
from the host return, including when checking an empty remaining trace.
-- @ref LLP 0002.003#34-producers — connect the value cursor to the frozen actual source trace.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source BlockData.blocks

theorem host_outside (run : Run) (index : Nat) (bound : index < SPromote.promotedImage.intentions.length) :
    BitVec.ofNat 64 run.base+BitVec.ofNat 64 (4*index) ≠ run.target.machine.x 30 := by
  intro equal
  have artifact := ReferenceEntry.artifact run.a run.base run.target run.space run.entry
  have pc := Word.codePC_index lexerS3 SPromote.promotedImage (ReferenceEntry.input run.a run.base) SPromote.promoted_placement
    artifact.aligned (ReferenceEntry.nowrap run.space) index bound
  change (BitVec.ofNat 64 run.base)+BitVec.ofNat 64 (4*index) = run.target.machine.x 30 at equal
  change CodePC SPromote.promotedImage.words SPromote.promotedImage.codeBitmap (BitVec.ofNat 64 run.base)
    ((BitVec.ofNat 64 run.base)+BitVec.ofNat 64 (4*index)) at pc
  rw [equal] at pc
  exact artifact.returnOutside pc.2.1

theorem cursor_instruction (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (instruction : Arm64.Instr) (rest : List Arm64.Instr) (located : Word.Located SPromote.promotedImage (instruction::rest) source) :
    instruction = (cursor.block.source[cursor.offset]'cursor.bound) := by
  have bound := (cursor.certificate.bounds cursor.offset cursor.bound).2.2
  have inside : cursor.block.start+cursor.offset < SPromote.promotedImage.intentions.length := by
    rw [SPromote.DecodeFacts.instruction_count]
    exact bound
  have actual := SPromote.TargetLookup.instruction (cursor.block.start+cursor.offset) bound
  have actual : Position.source (cursor.block.start+cursor.offset) =
      SPromote.promotedImage.intentions[cursor.block.start+cursor.offset]?.getD (.branch false 0) := by
    simpa only [Position.source] using actual
  have lookup : SPromote.promotedImage.intentions[cursor.block.start+cursor.offset]? = some (cursor.block.source[cursor.offset]'cursor.bound) := by
    rw [List.getElem?_eq_getElem inside]
    rw [List.getElem?_eq_getElem inside,Option.getD_some,←(cursor.certificate.row cursor.offset cursor.bound).1] at actual
    exact congrArg some actual.symm
  have pc : source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*(cursor.block.start+cursor.offset)) := by
    rw [cursor.machine.sourceEntry]
    exact cursor.machine.sourcePC
  exact SPromote.LinearUpgrade.instruction_unique SPromote.promotedImage source instruction _
    (by rw [SPromote.DecodeFacts.instruction_count]; decide) located.1 ⟨_,inside,lookup,pc⟩

theorem cursor_source_index (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target) :
    sourceIndex source = cursor.block.start+cursor.offset := by
  apply sourceIndex_of_pc source _ (cursor.certificate.bounds cursor.offset cursor.bound).2.2
  rw [cursor.machine.sourceEntry]
  exact cursor.machine.sourcePC

#print axioms cursor_instruction
end SClean.Split.Values
