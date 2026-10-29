import SClean.Split.Control.Graph

/-!
[inferred] Induction follows the supplied actual source trace. The cursor
identifies its head; its selected zero/one target words are located before
execution. A host return cannot be followed by another source instruction.
-- @ref LLP 0002.003#34-producers — identify the composed control path with the frozen source-PC projection.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks Demand.proposal TargetDemand.proposal Links.proposal
attribute [local irreducible] Position.source Position.target Position.point Position.kept

def anchor (run : Run) : Placement run := ⟨run.base,run.space⟩

theorem host_unlocated (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (pc : (sources (anchor run)).machine.pc = host run) (instruction : Arm64.Instr)
    (located : ∃ j, j < SPromote.promotedImage.intentions.length ∧
      SPromote.promotedImage.intentions[j]? = some instruction ∧
      (sources (anchor run)).machine.pc = (sources (anchor run)).entry.input.imageBase+BitVec.ofNat 64 (4*j)) : False := by
  obtain ⟨index,bound,_word,position⟩ := located
  rw [SPromote.DecodeFacts.instruction_count] at bound
  rw [pc,(heap.certified (anchor run)).1] at position
  exact host_not_code run (anchor run) index bound position

theorem project_head (run : Run) (cursor : Cursor) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (invariant : RowInvariant run cursor sources target)
    (rest : List Arm64.Instr) :
    project (Position.source cursor.index::rest) (sources (anchor run)) =
      (selected cursor.index).toList ++ project rest (nextSources cursor sources (anchor run)) := by
  have index := source_index run (anchor run) cursor.index cursor.bounds.2.2 _
    (invariant.heap.certified (anchor run)) (invariant.pcs.1 (anchor run))
  rw [nextSources_instruction cursor sources _ rfl]
  cases kept : Position.kept cursor.index with
  | false =>
    rw [project_deleted _ rest _ (by rw [index,kept])]
    simp only [selected,kept,Bool.false_eq_true,↓reduceIte,Option.toList_none,List.nil_append]
  | true =>
    rw [project_kept _ rest _ (by rw [index,kept]),index]
    simp only [selected,kept,↓reduceIte,Option.toList_some,List.cons_append,List.nil_append]

theorem optional_execute (instruction : Option Arm64.Instr) (target : FragmentV1Machine.State) :
    Word.execute instruction.toList target = optional instruction target := by
  cases instruction <;> rfl

theorem trace (run : Run) (instructions : List Arm64.Instr)
    (sources : Placement run → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (heap : Heap run sources target) (state : Active run sources target ∨ Finished run sources target)
    (located : Word.Located SPromote.promotedImage instructions (sources (anchor run)))
    (returned : (Word.execute instructions (sources (anchor run))).machine.pc = host run) :
    Word.Located cleanImage (project instructions (sources (anchor run))) target ∧
      (Word.execute (project instructions (sources (anchor run))) target).machine.pc = host run := by
  induction instructions generalizing sources target with
  | nil =>
    rcases state with ⟨cursor,invariant⟩ | finished
    · exact False.elim (host_not_code run (anchor run) cursor.index cursor.bounds.2.2
        (returned.symm.trans (invariant.pcs.1 (anchor run))))
    · exact ⟨trivial,finished.2⟩
  | cons instruction rest ih =>
    rcases state with ⟨cursor,invariant⟩ | finished
    · have current := source_current run (anchor run) (sources (anchor run)) cursor.index cursor.bounds.2.2
        (heap.certified (anchor run)).1 (invariant.pcs.1 (anchor run)) instruction located.1
      subst instruction
      obtain ⟨after,checked,prefixChecked⟩ := cursor.step
      have result := row run cursor sources target invariant after checked
      have next := graph_advance run cursor sources target invariant after prefixChecked result
      have tail := ih (nextSources cursor sources) (nextTarget cursor target) result.heap next located.2 returned
      rw [project_head run cursor sources target invariant rest]
      refine ⟨?_,?_⟩
      · apply (Word.located_append cleanImage _ _ target).mpr
        refine ⟨selected_located run cursor.index cursor.bounds.2.2 sources target heap.targetEntry invariant.pcs,?_⟩
        rw [optional_execute]
        exact tail.1
      · rw [Word.execute_append,optional_execute]
        exact tail.2
    · exact False.elim (host_unlocated run sources target heap (finished.1 (anchor run)) instruction located.1)

#print axioms trace
end SClean.Split.Control
