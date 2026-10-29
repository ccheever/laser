import STune.Split.Control.Source

/-!
[inferred] Recover the previous layer's live machine invariant at any
executed clean instruction. The witness is proved from its actual trace;
it adds no assumption to the frozen Run.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — reuse checked clean execution at arbitrary prefixes.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

namespace Old
abbrev Placement := SClean.Split.Control.Placement
abbrev Cursor := SClean.Split.Control.Cursor
abbrev RowInvariant := SClean.Split.Control.RowInvariant
abbrev Active := SClean.Split.Control.Active
abbrev Finished := SClean.Split.Control.Finished
abbrev Heap := SClean.Split.Control.Heap
abbrev selected := SClean.Split.Control.selected
end Old

def CleanWitness (old : SClean.Split.Run) (instruction : Arm64.Instr)
    (source : FragmentV1Machine.State) : Prop :=
  ∃ cursor : Old.Cursor, ∃ sources : Old.Placement old → FragmentV1Machine.State,
    Old.RowInvariant old cursor sources source ∧ Old.selected cursor.index = some instruction

theorem old_prefix_witness (old : SClean.Split.Run) (instructions : List Arm64.Instr)
    (sources : Old.Placement old → FragmentV1Machine.State) (target : FragmentV1Machine.State)
    (heap : Old.Heap old sources target) (state : Old.Active old sources target ∨ Old.Finished old sources target)
    (located : Word.Located SPromote.promotedImage instructions (sources (SClean.Split.Control.anchor old)))
    (head tail : List Arm64.Instr) (instruction : Arm64.Instr)
    (split : SClean.Split.project instructions (sources (SClean.Split.Control.anchor old)) = head++instruction::tail) :
    CleanWitness old instruction (Word.execute head target) := by
  induction instructions generalizing sources target head with
  | nil => simp only [SClean.Split.project] at split; cases head <;> cases split
  | cons current rest ih =>
    rcases state with ⟨cursor,invariant⟩ | finished
    · have actual := SClean.Split.Control.source_current old (SClean.Split.Control.anchor old)
        (sources (SClean.Split.Control.anchor old)) cursor.index cursor.bounds.2.2
        (heap.certified (SClean.Split.Control.anchor old)).1
        (invariant.pcs.1 (SClean.Split.Control.anchor old)) current located.1
      subst current
      obtain ⟨after,checked,prefixChecked⟩ := cursor.step
      have result := SClean.Split.Control.row old cursor sources target invariant after checked
      have next := SClean.Split.Control.graph_advance old cursor sources target invariant after prefixChecked result
      rw [SClean.Split.Control.project_head old cursor sources target invariant rest] at split
      cases chosen : SClean.Split.Control.selected cursor.index with
      | none =>
        rw [chosen] at split
        simp only [Option.toList_none,List.nil_append] at split
        have witness := ih (SClean.Split.Control.nextSources cursor sources)
          (SClean.Split.Control.nextTarget cursor target) result.heap next located.2 head split
        simpa only [SClean.Split.Control.nextTarget,chosen,SClean.Split.Control.optional] using witness
      | some candidate =>
        rw [chosen] at split
        simp only [Option.toList_some,List.cons_append,List.nil_append] at split
        cases head with
        | nil =>
          simp only [List.nil_append,List.cons.injEq] at split
          exact ⟨cursor,sources,invariant,chosen.trans (congrArg some split.1)⟩
        | cons first remaining =>
          simp only [List.cons_append,List.cons.injEq] at split
          obtain ⟨rfl,split⟩ := split
          have witness := ih (SClean.Split.Control.nextSources cursor sources)
            (SClean.Split.Control.nextTarget cursor target) result.heap next located.2 remaining split
          simpa only [Word.execute,SClean.Split.Control.nextTarget,chosen,SClean.Split.Control.optional] using witness
    · exact False.elim (SClean.Split.Control.host_unlocated old sources target heap
        (finished.1 (SClean.Split.Control.anchor old)) current located.1)

theorem clean_prefix_witness (old : SClean.Split.Run) (head tail : List Arm64.Instr)
    (instruction : Arm64.Instr) (split : old.cleaned = head++instruction::tail) :
    CleanWitness old instruction (Word.execute head old.target) :=
  old_prefix_witness old old.instructions (SClean.Split.Control.reference old) old.target
    (SClean.Split.Control.initial_heap old) (Or.inl (SClean.Split.Control.initial_active old))
    old.located head tail instruction split

#print axioms clean_prefix_witness
end STune.Split.Control
