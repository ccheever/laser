import SClean.Split.Values.Internal
import SClean.Split.Values.BetweenBlocks
import SClean.Split.Values.ProjectionStep

/-!
[inferred] Induct on the arbitrary actual returning source trace. The local
cursor advances inside or between checked blocks; a root return ends the
located source trace because fresh code cannot equal the caller's host link.
-- @ref LLP 0002.003#34-producers — derive terminal values on the frozen projection without another lane's row.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem walk (run : Run) (instructions : List Arm64.Instr) (source target : FragmentV1Machine.State)
    (cursor : Cursor run source target)
    (located : Word.Located SPromote.promotedImage instructions source)
    (safe : Word.Safe instructions source)
    (scope : SPromote.AccessClass.Path run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken instructions source)
    (reads : Source.ReadPath run.a.frames (BitVec.ofNat 64 run.base) 19984 instructions source)
    (returned : (Word.execute instructions source).machine.pc = run.target.machine.x 30) :
    EndValues run (Word.execute instructions source).machine (Word.execute (project instructions source) target).machine := by
  induction instructions generalizing source target with
  | nil =>
    have bound : cursor.block.start+cursor.offset < SPromote.promotedImage.intentions.length := by
      rw [SPromote.DecodeFacts.instruction_count]
      exact (cursor.certificate.bounds cursor.offset cursor.bound).2.2
    exact False.elim (host_outside run _ bound (cursor.machine.sourcePC.symm.trans returned))
  | cons instruction rest ih =>
    have actual := cursor_instruction run source target cursor instruction rest located
    change instruction = cursor.instruction at actual
    subst instruction
    obtain ⟨done⟩ := actual_row run source target cursor safe.1 scope.1 reads.1
    rw [Word.execute,projection_step run source target cursor rest]
    rcases done.control with graph | root
    · have nextCursor : Nonempty (Cursor run cursor.sourceAfter cursor.targetAfter) := by
        by_cases inside : cursor.offset+1 < cursor.block.source.size
        · exact inside_cursor run source target cursor done inside graph
        · have within := cursor.bound
          have last : cursor.offset+1 = cursor.block.source.size := by omega
          exact next_block_cursor run source target cursor done last graph
      obtain ⟨next⟩ := nextCursor
      exact ih cursor.sourceAfter cursor.targetAfter next located.2 safe.2 scope.2 reads.2 returned
    · have empty : rest = [] := by
        cases rest with
        | nil => rfl
        | cons next tail =>
          obtain ⟨index,bound,_lookup,pc⟩ := located.2.1
          have base : cursor.sourceAfter.entry.input.imageBase = BitVec.ofNat 64 run.base := by
            change source.entry.input.imageBase = _
            rw [cursor.machine.sourceEntry]
            rfl
          rw [base] at pc
          exact False.elim (host_outside run index bound (pc.symm.trans root.2.2.1))
      subst rest
      exact terminal_values run source target cursor done root

#print axioms walk
end SClean.Split.Values
