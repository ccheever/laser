import Validator.Showcase.LexerCore.RootRecovery.Selection
import Validator.Showcase.LexerCore.RootRecovery.Finish

/-!
[inferred] Restore the saved stack/depth, append one refusal, and take the
actual ordinary back edge or the twentieth-refusal break. No stage callback
or successful-execution assumption is used.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent root recovery composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open Hoare Hoare.CoreRules Recovery
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

theorem refusal_recovery_step (a : EntryInput) : RecoveryCorrect a := by
  intro c l s old depth refusal badCol scanned nonzero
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
  obtain ⟨q,restored,qReady,qStack,qTodo⟩ := restore_path (c := c2) scanned (Split.live_todo pLive _)
    pFrame pCallers pEffect pInputs rfl
  have depthTodo : q.todo = .stmt (.seq depthPart idPart) :: .stmt otherFields ::
      .stmt advance :: marker l.header.s.base a.n := by simpa only [depth_id_shape] using qTodo
  have third := unroll_seq (a := a) qReady.live depthTodo
  let c3 := { q with todo := (Task.stmt depthPart :: .stmt idPart :: .stmt otherFields ::
    .stmt advance :: marker l.header.s.base a.n) }
  obtain ⟨r,depthPath,rTodo,rReady,rInputs⟩ := prepare_depth (c := c3) (qReady.todo _) qStack depthBound rfl
  obtain ⟨w,fields,wReady,wTodo⟩ := write_fields rReady rTodo nrefLt refusalBounds ⟨lineLow,lineN⟩ ⟨colLow,colHigh⟩ rInputs
  obtain ⟨u,incremented,uReady,uTodo⟩ := increment_path wReady nrefLt wTodo
  obtain ⟨t,finished,progress⟩ := finish_recovery scanned nonzero uReady uTodo
  exact ⟨t,selected.trans (first.trans (second.trans (restored.trans (third.trans
    (depthPath.trans (fields.trans (incremented.trans finished))))))),progress⟩

#print axioms refusal_recovery_step

end Validator.Showcase.FragmentV1.Lexer.RootSplit
