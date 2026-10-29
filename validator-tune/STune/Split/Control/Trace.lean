import STune.Split.Control.Row
import STune.Split.Control.Graph
import STune.Split.Control.TraceInterface

/-!
[inferred] The actual source list decreases at every induction step, including
erased target instructions. A host return cannot precede another located
source instruction, so no target word is emitted after the host return.
-- @ref LLP 0002.003#34-producers — identify semantic replay with the frozen source-PC projection.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem trace (verified : ∀ n, n < 964 → replayCheck (blockAt n) = true)
    (calls : ∀ index, index < 6027 → ∀ off, Certificate.source index = .branch true off → index ∈ controlLive.calls)
    (flows : ∀ index, index < 6027 → flowCheck index = true)
    (run : Run) (instructions : List Instr) (source target : FragmentV1Machine.State)
    (history : History run instructions source) (heap : Heap run source target)
    (state : Active run source target ∨ Finished run source target)
    (located : Word.Located SClean.cleanImage instructions source) (safe : Word.Safe instructions source)
    (returned : (Word.execute instructions source).machine.pc = host run) :
    Word.Located tunedImage (project instructions source) target ∧
      (Word.execute (project instructions source) target).machine.pc = host run := by
  induction instructions generalizing source target with
  | nil =>
    rcases state with ⟨cursor,⟨invariant⟩⟩ | finished
    · exact False.elim (host_not_index run cursor.index cursor.bounds.2.2 (returned.symm.trans invariant.pcs.1))
    · exact ⟨trivial,finished.2⟩
  | cons instruction rest ih =>
    rcases state with ⟨cursor,⟨invariant⟩⟩ | finished
    · have current := source_current run source target heap cursor.index cursor.bounds.2.2 invariant.pcs.1 instruction located.1
      subst instruction
      obtain ⟨after,checked,reached,extra⟩ := cursor.step
      have result := row_step calls run cursor source target invariant rest history safe.1 (flows cursor.index cursor.bounds.2.2) extra after checked
      have next := graph_advance verified run cursor source target invariant after reached result.1 result.2
      have tail := ih (Word.exec (Certificate.source cursor.index) source) (optional (selected cursor.index) target)
        history.next result.1.heap next located.2 safe.2 returned
      rw [project_head run cursor source target invariant rest]
      constructor
      · apply (Word.located_append tunedImage _ _ target).mpr
        refine ⟨selected_at run cursor source target invariant,?_⟩
        rw [optional_execute]
        exact tail.1
      · rw [Word.execute_append,optional_execute]
        exact tail.2
    · exact False.elim (host_unlocated run source target heap finished.1 instruction located.1)

end STune.Split.Control
