import S6.LexSpans.RestoreSetupJoint
import S6.LexSpans.DepthJoint
import S6.LexSpans.RefusalWriteJoint
import S6.LexSpans.RefusalIncrementJoint
import S6.LexSpans.FinishRecoveryJoint
import Validator.Showcase.LexerCore.RootRecovery.Selection
import Validator.Showcase.LexerCore.RootRecovery.Finish

/-!
[inferred] Restore the saved stack/depth, append one refusal, and take the
actual ordinary back edge or the twentieth-refusal break. No stage callback
or successful-execution assumption is used.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete actual paired refusal-recovery path.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare Hoare.CoreRules Recovery
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

theorem refusal_recovery_source_joint (scanned : ScannedReady a c l s old depth refusal badCol)
    (source : LineSource a c scope l s old depth refusal badCol) (nonzero : refusal≠0) :
    ∃ t final mode, Path a c t ∧ NextLine a l.header.s.base t final mode ∧
      ScanLine.Prefix fullLayouts fullProgram [recoveryStatementSource,advanceSource] scope mode final := by
  rcases scanned_arithmetic scanned with
    ⟨nrefLt,lineLow,lineN,_,_,_,depthBound,_,colLow,colHigh⟩
  have refusalUpper : refusal ≤ 7 := scanned.2.2.2.2.2.2.2.2.1
  have refusalBounds : 1 ≤ refusal ∧ refusal ≤ 7 := ⟨Nat.pos_of_ne_zero nonzero,refusalUpper⟩
  obtain ⟨p,selected,pLive,pFrame,pCallers,pEffect,pInputs,pTodo⟩ := select_refusal scanned nonzero
  have shapeTodo : p.todo = .stmt (.seq (.seq restoreSetup depthAndId) otherFields) ::
      .stmt advance :: marker l.header.s.base a.n := by simpa only [refused_shape] using pTodo
  have first := unroll_seq (a := a) pLive shapeTodo
  let c1 := { p with todo := (Task.stmt (.seq restoreSetup depthAndId) :: .stmt otherFields ::
    .stmt advance :: marker l.header.s.base a.n) }
  have second := unroll_seq (a := a) (c := c1) (Split.live_todo pLive _) rfl
  let c2 := { p with todo := (Task.stmt restoreSetup :: .stmt depthAndId :: .stmt otherFields ::
    .stmt advance :: marker l.header.s.base a.n) }
  obtain ⟨q,restoredScope,restored,qReady,qStack,qTodo,restoredSource,sourceRestore⟩ := restore_setup_source_joint (c := c2) scanned (Split.live_todo pLive _)
    pFrame pCallers pEffect pInputs source rfl
  have depthTodo : q.todo = .stmt (.seq depthPart idPart) :: .stmt otherFields ::
      .stmt advance :: marker l.header.s.base a.n := by simpa only [depth_id_shape] using qTodo
  have third := unroll_seq (a := a) qReady.live depthTodo
  let c3 := { q with todo := (Task.stmt depthPart :: .stmt idPart :: .stmt otherFields ::
    .stmt advance :: marker l.header.s.base a.n) }
  obtain ⟨r,depthPath,rTodo,rReady,rInputs,depthSource,sourceDepth⟩ := depth_source_joint (c := c3) (qReady.todo _) (restoredSource.with_todo) qStack depthBound rfl
  obtain ⟨w,fields,wReady,wTodo,wSource,sourceFields⟩ := refusal_write_source_joint rReady depthSource rTodo nrefLt refusalBounds ⟨lineLow,lineN⟩ ⟨colLow,colHigh⟩ rInputs
  obtain ⟨u,incremented,uReady,uTodo,uSource,sourceIncrement⟩ := refusal_increment_source_joint wReady wSource nrefLt wTodo
  obtain ⟨t,final,mode,finished,progress,sourceFinish⟩ := finish_recovery_source_joint scanned nonzero uReady uSource uTodo
  have sourceTest : ExprPath fullLayouts fullProgram recoveryConditionSource scope (.bool true) scope := by
    have tested := nat_ne (layouts := fullLayouts) (p := fullProgram) (ExprPath.var source.refusal)
      (ExprPath.num (k := .u32) (n := 0) (by decide)) (by change refusal<2^32; omega) (by decide)
    have different : (refusal != 0)=true := by simpa only [bne_iff_ne] using nonzero
    simpa only [recoveryConditionSource,different] using tested
  have sourceBody := sourceRestore.append (sourceDepth.append (sourceFields.append (sourceIncrement.append sourceFinish)))
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram [recoveryStatementSource,advanceSource] scope mode final := by
    rw [recovery_statement_source_shape]
    apply ScanLine.Prefix.branch sourceTest
    simpa only [ite_true,refusal_body_source_shape,List.append_eq,List.cons_append,List.nil_append,List.append_assoc] using sourceBody
  exact ⟨t,final,mode,selected.trans (first.trans (second.trans (restored.trans (third.trans
    (depthPath.trans (fields.trans (incremented.trans finished))))))),progress,sourcePath⟩

#print axioms refusal_recovery_source_joint

end S6.LexSpans
