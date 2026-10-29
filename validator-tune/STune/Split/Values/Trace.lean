import STune.Split.Values.Terminal

/-!
[inferred] The actual located source trace selects each replayed recipe.
Its read and return monitors are theorems about that same trace.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — lift actual block interpretation to returned register values.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal common nexts

theorem trace_values (run : STune.Run) (instructions : List Instr) (source target : FragmentV1Machine.State)
    (cursor : Cursor run source target) (located : Word.Located SClean.cleanImage instructions source)
    (safe : Word.Safe instructions source) (reads : SourceReads.Path run.a instructions source)
    (returns : SourceReads.ReturnsPath run.a (run.target.machine.x 30) instructions source)
    (returned : (Word.execute instructions source).machine.pc = run.target.machine.x 30) :
    EndValues run (Word.execute instructions source) (Word.execute (STune.project instructions source) target) := by
  induction instructions generalizing source target with
  | nil => exact False.elim (host_outside run cursor.index (Nat.le_of_lt cursor.indexBound) (cursor.machine.sourcePC.symm.trans returned))
  | cons instruction rest ih =>
    have same := cursor.source_instruction instruction located.1
    subst instruction
    obtain ⟨done⟩ := actual_row run source target cursor safe.1 reads.1 returns.1
    rw [cursor.projection_execute rest]
    change EndValues run (Word.execute rest cursor.sourceAfter) (Word.execute (STune.project rest cursor.sourceAfter) cursor.targetAfter)
    rcases done.control with graph | root
    · obtain ⟨nextCursor⟩ := row_next run source target cursor done graph
      exact ih cursor.sourceAfter cursor.targetAfter nextCursor located.2 safe.2 reads.2 returns.2 returned
    · cases rest with
      | nil => exact terminal_values run source target cursor done root
      | cons instruction tail =>
        obtain ⟨index,bound,lookup,pc⟩ := located.2.1
        have indexBound : index < 6027 := by rw [←SClean.DecodeFacts.instruction_count]; exact bound
        have base : cursor.sourceAfter.entry.input.imageBase = run.a.imageBase := by
          change source.entry.input.imageBase = run.a.imageBase
          rw [cursor.machine.sourceEntry]
          rfl
        rw [base] at pc
        exact False.elim (host_outside run index (Nat.le_of_lt indexBound) (pc.symm.trans root.sourceReturn))

#print axioms trace_values
end STune.Split.Values
