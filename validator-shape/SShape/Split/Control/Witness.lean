import SShape.Split.Control.Source

/-! [inferred] The actual tuned trace retains its proved predecessor history.
This exposes source read/store provenance at any tuned instruction, including
indexed loads introduced by layer 3.
-- @ref LLP 0002.003#34-producers — recover actual execution facts, not a symbolic call summary.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

namespace Old
abbrev Cursor := STune.Split.Control.Cursor
abbrev RowInvariant := STune.Split.Control.RowInvariant
abbrev History := STune.Split.Control.History
abbrev Heap := STune.Split.Control.Heap
abbrev Active := STune.Split.Control.Active
abbrev Finished := STune.Split.Control.Finished
abbrev selected := STune.Certificate.selected
abbrev source := STune.Certificate.source
abbrev optional := STune.Split.Control.optional
end Old

structure TunedWitness (old : STune.Run) (instruction : Instr) (target : FragmentV1Machine.State) where
  cursor : Old.Cursor
  source : FragmentV1Machine.State
  rest : List Instr
  invariant : Old.RowInvariant old cursor source target
  history : Old.History old (Old.source cursor.index::rest) source
  chosen : STune.Certificate.selected cursor.index = some instruction

theorem old_prefix_witness (old : STune.Run) (instructions : List Instr)
    (source target : FragmentV1Machine.State)
    (history : Old.History old instructions source) (heap : Old.Heap old source target)
    (state : Old.Active old source target ∨ Old.Finished old source target)
    (located : Word.Located SClean.cleanImage instructions source) (safe : Word.Safe instructions source)
    (head tail : List Instr) (instruction : Instr)
    (split : STune.project instructions source = head++instruction::tail) :
    Nonempty (TunedWitness old instruction (Word.execute head target)) := by
  induction instructions generalizing source target head with
  | nil => simp only [STune.project] at split; cases head <;> cases split
  | cons current rest ih =>
    rcases state with ⟨cursor,⟨invariant⟩⟩ | finished
    · have actual := STune.Split.Control.source_current old source target heap cursor.index cursor.bounds.2.2
        invariant.pcs.1 current located.1
      subst current
      obtain ⟨after,checked,reached,extra⟩ := cursor.step
      have result := STune.Split.Control.row_step STune.Split.Control.call_member old cursor source target invariant rest
        history safe.1 (STune.Split.Control.flow_checked cursor.index cursor.bounds.2.2) extra after checked
      have next := STune.Split.Control.graph_advance STune.Split.Control.replay_checked old cursor source target invariant
        after reached result.1 result.2
      rw [STune.Split.Control.project_head old cursor source target invariant rest] at split
      cases chosen : STune.Certificate.selected cursor.index with
      | none =>
        rw [chosen] at split
        simp only [Option.toList_none,List.nil_append] at split
        have witness := ih _ _ history.next result.1.heap next located.2 safe.2 head split
        simpa only [Old.optional,chosen,STune.Split.Control.optional] using witness
      | some candidate =>
        rw [chosen] at split
        simp only [Option.toList_some,List.cons_append,List.nil_append] at split
        cases head with
        | nil =>
          simp only [List.nil_append,List.cons.injEq] at split
          exact ⟨⟨cursor,source,rest,invariant,history,chosen.trans (congrArg some split.1)⟩⟩
        | cons first remaining =>
          simp only [List.cons_append,List.cons.injEq] at split
          obtain ⟨rfl,split⟩ := split
          have witness := ih _ _ history.next result.1.heap next located.2 safe.2 remaining split
          simpa only [Word.execute,Old.optional,chosen,STune.Split.Control.optional] using witness
    · exact False.elim (STune.Split.Control.host_unlocated old source target heap finished.1 current located.1)

theorem tuned_prefix_witness (old : STune.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.tuned = head++instruction::tail) :
    Nonempty (TunedWitness old instruction (Word.execute head old.target)) := by
  obtain ⟨history⟩ := STune.Split.Control.initial_history old
  exact old_prefix_witness old old.instructions _ _ history (STune.Split.Control.initial_heap old)
    (Or.inl (STune.Split.Control.initial_active STune.Split.Control.replay_checked old))
    old.located old.safe head tail instruction split

end SShape.Split.Control
