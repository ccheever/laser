import S4Shape.V2.Prep.EofScalar

-- @ref LLP 0002.003#118-s4-the-route — retain the EOF range admission's unchanged allocation epoch so no call can hide before its actual body head.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.Eof
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

theorem root_eof_admission (a : EntryInput) (c : Config) (s : LexState) (count consumed i available : Nat)
    (previous : Option (List Nat)) (ready : Ready a c s count consumed available)
    (reads : Inputs c (loopEnv a s count consumed i)) (lower : 1 ≤ i) (upper : i ≤ count)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) :
    ∃ t, Path a { c with todo := .loopHead loopPrep loopTest loopAnn loopBody previous :: c.todo } t ∧
      Ready a t s count consumed available ∧ Inputs t (loopEnv a s count consumed i) ∧
      t.todo = (if i < count then .stmt loopBody ::
        .loopNext loopPrep loopTest loopAnn loopBody [9007199254740991-i] :: c.todo else c.todo) ∧ t.state.nextCell = c.state.nextCell := by
  have slots := ready.stack.2.1
  have bound : i ≤ 5793 := by omega
  have firstStep := CoreRules.step_loopHead lexerS3 c (prep := loopPrep) (cond := loopTest)
    (body := loopBody) (previous := previous) (loop_invariants a c s count consumed i reads lower bound)
  have first := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a (Split.live_todo ready.live _) firstStep
  obtain ⟨middle,prepared,mReady,effect,agree,allocation⟩ := eof_scalar_no_allocation
    (c := { c with todo := .loopTest loopPrep loopTest loopAnn loopBody previous :: c.todo })
    (ready.todo _) reads (loop_prep_exec a s count consumed i) rfl rfl ready.bounded ready.credit (by
      simp [loopEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have middleReads : Inputs middle (loopEnv a s count consumed i) := inputs_of_agrees agree (by
    simp [loopEnv,inputs,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have rest : middle.todo = .loopTest loopPrep loopTest loopAnn loopBody previous :: c.todo := by
    cases prepared.segment with | normal _ rest _ => exact rest
  have firstTwo := first.trans (checked_path prepared effect)
  have tested := loop_condition a middle s count consumed i middleReads upper slots
  by_cases inside : i < count
  · have trueTest : evalBool middle.frame middle.state loopTest = .ok true := by simpa [inside] using tested
    have nextStep := CoreRules.step_loopTest_true (prep := loopPrep) (body := loopBody) (ann := loopAnn)
      (previous := previous) lexerS3 { middle with todo := c.todo }
      (9007199254740991-i) trueTest (by rfl) (by rfl) (by rfl)
      (by rfl) (loop_measure a middle s count consumed i middleReads bound)
      (by omega) decrease
    have actual : step lexerS3 middle = .next { middle with todo := (.stmt loopBody ::
        .loopNext loopPrep loopTest loopAnn loopBody [9007199254740991-i] :: c.todo) } := by
      simpa only [←rest] using nextStep
    exact ⟨_,firstTwo.trans (Split.Path.todoStep (writes := rootWrites a) (mutable := []) a mReady.live actual),mReady.todo _,middleReads,by simp [inside],allocation⟩
  · have falseTest : evalBool middle.frame middle.state loopTest = .ok false := by simpa [inside] using tested
    have nextStep := CoreRules.step_loopTest_false lexerS3 { middle with todo := c.todo }
      (prep := loopPrep) (body := loopBody) (ann := loopAnn) (previous := previous) falseTest
    have actual : step lexerS3 middle = .next { middle with todo := c.todo } := by
      simpa only [←rest] using nextStep
    exact ⟨_,firstTwo.trans (Split.Path.todoStep (writes := rootWrites a) (mutable := []) a mReady.live actual),mReady.todo _,middleReads,by simp [inside],allocation⟩


#print axioms root_eof_admission
end S4Shape.Callee
