import Validator.Showcase.LexerCore.RootSnapshot.Assembly

/-!
[inferred] Owned prefix: RootSnapshot/. The declaration recovery newline and charged
live-to-saved copy execute along the exact frozen continuation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent root composition stage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open Hoare Structural Snapshot
set_option backward.isDefEq.respectTransparency false

theorem snapshot_step (a : EntryInput) (helpers : HelperSummaries a) :
    SnapshotCorrect a := by
  intro c l ready
  obtain ⟨t,after,checked,effect,post⟩ := snapshot_checked a helpers c l ready
  let base := {c with todo := .stmt afterSnapshot :: marker l.header.s.base a.n}
  have enter := step_seq lexerS3 {c with todo := marker l.header.s.base a.n} snapshot afterSnapshot
  have enterActual : step lexerS3 c = .next {base with todo := .stmt snapshot :: base.todo} := by
    rw [← line_tail_shape] at enter
    rwa [Split.restore_todo ready.2.2.2.2] at enter
  have p1 : Path a c {base with todo := .stmt snapshot :: base.todo} :=
    Split.Path.todoStep a ready.2.1.2.1 enterActual
  have p2 : Path a {base with todo := .stmt snapshot :: base.todo} t := path_of_checked checked effect
  exact ⟨t,after,after.depth,p1.trans p2,post⟩

#print axioms snapshot_step
end Validator.Showcase.FragmentV1.Lexer.RootSplit
