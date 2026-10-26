import S4Shape.V2.Prep.RootRecoveryFinish
import S4Shape.V2.Prep.RootCoveredStages

-- @ref LLP 0002.003#118-s4-the-route — retain exact allocation equality in the frozen refusal-recovery execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.Recovery
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {origin c t : Config}

theorem root_recovery_resources : RootRecoveryResources := by
  intro a entry pre c l s old depth refusal badCol scanned nonzero source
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
  obtain ⟨q,restored,qReady,qStack,qTodo,qEpoch⟩ := root_recovery_restore_no_allocation (c := c2) scanned (Split.live_todo pLive _)
    pFrame pCallers pEffect pInputs rfl
  have depthTodo : q.todo = .stmt (.seq depthPart idPart) :: .stmt otherFields ::
      .stmt advance :: marker l.header.s.base a.n := by simpa only [depth_id_shape] using qTodo
  have third := unroll_seq (a := a) qReady.live depthTodo
  let c3 := { q with todo := (Task.stmt depthPart :: .stmt idPart :: .stmt otherFields ::
    .stmt advance :: marker l.header.s.base a.n) }
  obtain ⟨r,depthPath,rTodo,rReady,rInputs,rEpoch⟩ := root_recovery_depth_no_allocation (c := c3) (qReady.todo _) qStack depthBound rfl
  obtain ⟨w,fields,wReady,wTodo,wEpoch⟩ := root_recovery_fields_no_allocation rReady rTodo nrefLt refusalBounds ⟨lineLow,lineN⟩ ⟨colLow,colHigh⟩ rInputs
  obtain ⟨u,incremented,uReady,uTodo,uEpoch⟩ := root_recovery_increment_no_allocation wReady nrefLt wTodo
  obtain ⟨t,finished,progress,tEpoch⟩ := root_recovery_finish_no_allocation scanned nonzero uReady uTodo
  have path := selected.trans (first.trans (second.trans (restored.trans (third.trans
    (depthPath.trans (fields.trans (incremented.trans finished)))))))
  have epoch : t.state.nextCell = c.state.nextCell :=
    tEpoch.trans (uEpoch.trans (wEpoch.trans (rEpoch.trans (qEpoch.trans pEffect.1))))
  exact ⟨t,root_covered_of_no_allocation path epoch,progress⟩

#print axioms root_recovery_resources
end S4Shape.Callee
