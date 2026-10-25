import Validator.Showcase.LexerCore.RootEof.LoopBody
import Validator.Showcase.LexerCore.Rules.Clauses
import Validator.Showcase.LexerCore.Rules.LoopSteps

/-!
[inferred] Admission checks the frozen range annotation and decreasing size
rank, including on the final false test.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — execute loop annotations at their actual boundaries.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem invariants_shape : loopAnn.invariants =
  [⟨.binary .ge .unsigned (.local "$rangeCursor326") (.local "$rangeStart324"),
    ⟨"lexer.lsr",322,5,[]⟩⟩] := rfl
private theorem rank_shape : loopAnn.rank =
  .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor326") := rfl

theorem loop_invariants (a : EntryInput) (c : Config) (s : LexState) (count consumed i : Nat)
    (reads : Inputs c (loopEnv a s count consumed i)) (lower : 1 ≤ i) (upper : i ≤ 5793) :
    checkClauses c.frame c.state loopAnn.invariants = .ok none := by
  apply CoreRules.Symbolic.clauses_sound (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ none
  have bound : i < 2^64 := by omega
  simp [invariants_shape,CoreRules.Symbolic.clauses,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,
    loopEnv,u64,CoreRules.unsigned_ge,Width.bits,Nat.mod_eq_of_lt bound,lower,
    Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem loop_condition (a : EntryInput) (c : Config) (s : LexState) (count consumed i : Nat)
    (reads : Inputs c (loopEnv a s count consumed i)) (upper : i ≤ count) (slots : count ≤ 5793) :
    evalBool c.frame c.state loopTest = .ok (decide (i < count)) := by
  have bound : i < 2^64 := by omega
  have countBound : count < 2^64 := by omega
  have eval : CoreRules.Symbolic.eval (loopEnv a s count consumed i) CoreRules.Symbolic.noLengths loopTest =
      .ok (.bool (decide (i < count))) := by
    simp [loop_test_shape,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,loopEnv,u64,
      CoreRules.unsigned_lt,Width.bits,Nat.mod_eq_of_lt bound,Nat.mod_eq_of_lt countBound,
      Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold evalBool
  rw [CoreRules.Symbolic.eval_sound (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ _ eval]
  rfl

theorem loop_measure (a : EntryInput) (c : Config) (s : LexState) (count consumed i : Nat)
    (reads : Inputs c (loopEnv a s count consumed i)) (upper : i ≤ 5793) :
    eval c.frame c.state loopAnn.rank = .ok (u64 (9007199254740991-i)) := by
  apply CoreRules.Symbolic.eval_sound (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ _
  have sub := CoreRules.ofNat64_sub 9007199254740991 i (by omega) (by omega)
  simp [rank_shape,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,loopEnv,u64,
    CoreRules.unsigned_sub,sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem admission (a : EntryInput) (c : Config) (s : LexState) (count consumed i available : Nat)
    (previous : Option (List Nat)) (ready : Ready a c s count consumed available)
    (reads : Inputs c (loopEnv a s count consumed i)) (lower : 1 ≤ i) (upper : i ≤ count)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) :
    ∃ t, Path a { c with todo := .loopHead loopPrep loopTest loopAnn loopBody previous :: c.todo } t ∧
      Ready a t s count consumed available ∧ Inputs t (loopEnv a s count consumed i) ∧
      t.todo = (if i < count then .stmt loopBody ::
        .loopNext loopPrep loopTest loopAnn loopBody [9007199254740991-i] :: c.todo else c.todo) := by
  have slots := ready.stack.2.1
  have bound : i ≤ 5793 := by omega
  have firstStep := CoreRules.step_loopHead lexerS3 c (prep := loopPrep) (cond := loopTest)
    (body := loopBody) (previous := previous) (loop_invariants a c s count consumed i reads lower bound)
  have first := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a (Split.live_todo ready.live _) firstStep
  obtain ⟨middle,prepared,mReady,effect,agree⟩ := scalar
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
      (by rw [rank_shape]; rfl) (loop_measure a middle s count consumed i middleReads bound)
      (by omega) decrease
    have actual : step lexerS3 middle = .next { middle with todo := (.stmt loopBody ::
        .loopNext loopPrep loopTest loopAnn loopBody [9007199254740991-i] :: c.todo) } := by
      simpa only [←rest] using nextStep
    exact ⟨_,firstTwo.trans (Split.Path.todoStep (writes := rootWrites a) (mutable := []) a mReady.live actual),mReady.todo _,middleReads,by simp [inside]⟩
  · have falseTest : evalBool middle.frame middle.state loopTest = .ok false := by simpa [inside] using tested
    have nextStep := CoreRules.step_loopTest_false lexerS3 { middle with todo := c.todo }
      (prep := loopPrep) (body := loopBody) (ann := loopAnn) (previous := previous) falseTest
    have actual : step lexerS3 middle = .next { middle with todo := c.todo } := by
      simpa only [←rest] using nextStep
    exact ⟨_,firstTwo.trans (Split.Path.todoStep (writes := rootWrites a) (mutable := []) a mReady.live actual),mReady.todo _,middleReads,by simp [inside]⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Eof
