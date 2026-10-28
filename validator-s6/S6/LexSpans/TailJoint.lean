import S6.LexSpans.IndentationJoint
import S6.LexSpans.PostScanJoint
import Validator.Showcase.LexerCore.RootSnapshot.Step

/-!
[inferred] Every nonblank line executes its actual declaration/snapshot,
indentation, scan and post-scan continuation at the corresponding source Scope.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired nonblank line tail.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def tailSource : List Surface.Stmt := snapshotSource ++ afterSnapshotSource ++ [recoveryStatementSource,advanceSource]

theorem tail_source_shape : loopBody.drop 9 = tailSource := rfl

theorem tail_source_joint (helpers : Joint.HelpersReady) (scan : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (ready : LineReady a c l) (view : RootView a c scope (lineState l) l.header.count)
    (posRead : machineRead scope.context scope.loans "pos" = .ok (Val.nat .size l.pos))
    (endRead : machineRead scope.context scope.loans "end" = .ok (Val.nat .size l.finish))
    (nextRead : machineRead scope.context scope.loans "next" = .ok (Val.nat .size l.next))
    (tabRead : machineRead scope.context scope.loans "tab" = .ok (.bool l.tab)) :
    ∃ t final mode, Path a c t ∧ NextLine a l.header.s.base t final mode ∧
      ScanLine.Prefix fullLayouts fullProgram tailSource scope mode final := by
  obtain ⟨m,state,middle,checked,effect,snapshot,before,sourceSnapshot⟩ := snapshot_line_joint helpers ready view posRead endRead nextRead tabRead
  let base := {c with todo := .stmt afterSnapshot::marker l.header.s.base a.n}
  have enter := step_seq lexerS3 {c with todo := marker l.header.s.base a.n} Snapshot.snapshot afterSnapshot
  have enterActual : step lexerS3 c = .next {base with todo := .stmt Snapshot.snapshot::base.todo} := by
    rw [←Snapshot.line_tail_shape] at enter
    rwa [Split.restore_todo ready.2.2.2.2] at enter
  have p1 : Path a c {base with todo := .stmt Snapshot.snapshot::base.todo} := Split.Path.todoStep a ready.2.1.2.1 enterActual
  have p2 : Path a {base with todo := .stmt Snapshot.snapshot::base.todo} m := Structural.path_of_checked checked effect
  obtain ⟨p,after,count,code,bad,scanScope,p3,scanned,scanSource,sourceIndent⟩ :=
    indentation_source_joint a helpers scan m l state state.depth snapshot before
  obtain ⟨t,final,mode,p4,progress,sourcePost⟩ := post_scan_source_joint helpers scanned scanSource
  exact ⟨t,final,mode,p1.trans (p2.trans (p3.trans p4)),progress,
    by simpa only [tailSource,List.append_assoc] using sourceSnapshot.append (sourceIndent.append sourcePost)⟩

#print axioms tail_source_joint
end S6.LexSpans
