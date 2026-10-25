import Validator.Showcase.LexerCore.RootRecovery.Body
import Validator.Showcase.LexerCore.Rules.Arithmetic
import Validator.Showcase.LexerCore.Rules.Clauses
import Validator.Showcase.LexerCore.Rules.LoopSteps

/-!
[inferred] Execute the frozen recovery range invariant and its real decreasing
rank. The same initialized-prefix invariant covers the final false test.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — range admission and back edges.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

private theorem prep_shape : copyPrep = .assign "j@8094" (.local "$rangeCursor274") := rfl
private theorem test_shape : copyTest = .binary .lt .unsigned (.local "$rangeCursor274") (.local "$rangeEnd273") := rfl
private theorem invariants_shape : copyAnn.invariants =
  [⟨.binary .ge .unsigned (.local "$rangeCursor274") (.local "$rangeStart272"),⟨"lexer.lsr",291,7,[]⟩⟩] := rfl
private theorem rank_shape : copyAnn.rank =
  .binary .sub .unsigned (.lit (u64 9007199254740991)) (.local "$rangeCursor274") := rfl

theorem scalar (inv : CopyInv a c s count savedDepth next refusal badCol i)
    (reads : Inputs c env)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames
      CoreRules.Symbolic.noLengths env stmt = .ok (env',none))
    (lookups : ∀ nv ∈ commonEnv a s count count savedDepth next refusal badCol,
      CoreRules.Symbolic.read env' nv.1 = .ok nv.2) :
    ∃ t, CoreRules.Checked lexerS3 a stmt c .normal [] t ∧
      CopyInv a t s count savedDepth next refusal badCol i ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ CoreRules.Symbolic.Agrees t.frame t.state env' := by
  obtain ⟨t,checked,frame,effect,agree⟩ := CoreRules.Symbolic.exec_sound lexerS3 a stmt c
    inv.ready.live.shape inv.ready.live.distinct (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  exact ⟨t,checked,inv.local frame callers effect (inputs_of_agrees agree lookups),
    (effect_of_local inv.ready.live frame callers effect).weaken (fun _ impossible => impossible.elim),agree⟩

theorem core_path (checked : CoreRules.Checked lexerS3 a stmt c .normal [] t)
    (effect : Effect LaserFragment.fn_935 c t (rootWrites a)) :
    Path a { c with todo := .stmt stmt :: c.todo } t :=
  ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,effect⟩

theorem prep_exec (a : EntryInput) (s : LexState) (count savedDepth next refusal badCol i : Nat) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames CoreRules.Symbolic.noLengths
      (loopEnv a s count savedDepth next refusal badCol i) copyPrep =
      .ok (("j@8094",u64 i)::loopEnv a s count savedDepth next refusal badCol i,none) := by
  rw [prep_shape]
  apply CoreRules.Symbolic.pure_assign (value := u64 i) _ decl_j_8094 (by simp [protectedNames]) rfl
  simp [CoreRules.Symbolic.eval,CoreRules.Symbolic.read,loopEnv,Option.toExcept]

theorem loop_invariants (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol i : Nat)
    (reads : Inputs c (loopEnv a s count savedDepth next refusal badCol i)) (bound : i ≤ 5793) :
    checkClauses c.frame c.state copyAnn.invariants = .ok none := by
  apply CoreRules.Symbolic.clauses_sound (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ none
  have small : i < 2^64 := by omega
  simp [invariants_shape,CoreRules.Symbolic.clauses,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,
    loopEnv,u64,CoreRules.unsigned_ge,Width.bits,Nat.mod_eq_of_lt small,
    Value.asBool,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem loop_condition (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol i : Nat)
    (reads : Inputs c (loopEnv a s count savedDepth next refusal badCol i)) (upper : i ≤ count)
    (slots : count ≤ 5793) : evalBool c.frame c.state copyTest = .ok (decide (i < count)) := by
  have small : i < 2^64 := by omega
  have countSmall : count < 2^64 := by omega
  have eval : CoreRules.Symbolic.eval (loopEnv a s count savedDepth next refusal badCol i)
      CoreRules.Symbolic.noLengths copyTest = .ok (.bool (decide (i < count))) := by
    simp [test_shape,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,loopEnv,u64,CoreRules.unsigned_lt,
      Width.bits,Nat.mod_eq_of_lt small,Nat.mod_eq_of_lt countSmall,Option.toExcept,
      Bind.bind,Except.bind,Pure.pure,Except.pure]
  unfold evalBool
  rw [CoreRules.Symbolic.eval_sound (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ _ eval]
  rfl

theorem loop_measure (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol i : Nat)
    (reads : Inputs c (loopEnv a s count savedDepth next refusal badCol i)) (upper : i ≤ 5793) :
    eval c.frame c.state copyAnn.rank = .ok (u64 (9007199254740991-i)) := by
  apply CoreRules.Symbolic.eval_sound (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ _
  have sub := CoreRules.ofNat64_sub 9007199254740991 i (by omega) (by omega)
  simp [rank_shape,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,loopEnv,u64,
    CoreRules.unsigned_sub,sub,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem admission (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol i : Nat) (previous : Option (List Nat))
    (inv : CopyInv a c s count savedDepth next refusal badCol i)
    (reads : Inputs c (loopEnv a s count savedDepth next refusal badCol i)) (upper : i ≤ count)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ 9007199254740991-i < old) :
    ∃ t, Path a { c with todo := .loopHead copyPrep copyTest copyAnn copyBody previous :: c.todo } t ∧
      CopyInv a t s count savedDepth next refusal badCol i ∧
      Inputs t (("j@8094",u64 i)::loopEnv a s count savedDepth next refusal badCol i) ∧
      t.todo = (if i < count then .stmt copyBody ::
        .loopNext copyPrep copyTest copyAnn copyBody [9007199254740991-i] :: c.todo else c.todo) := by
  have slots := inv.ready.saved.2.1
  have bound : i ≤ 5793 := by omega
  have firstStep := CoreRules.step_loopHead lexerS3 c (prep := copyPrep) (cond := copyTest)
    (body := copyBody) (previous := previous) (loop_invariants a c s count savedDepth next refusal badCol i reads bound)
  have first := Split.Path.todoStep (writes := rootWrites a) (mutable := []) a (Split.live_todo inv.ready.live _) firstStep
  obtain ⟨middle,prepared,mInv,effect,agree⟩ := scalar
    (c := { c with todo := .loopTest copyPrep copyTest copyAnn copyBody previous :: c.todo })
    (inv.todo _) reads (prep_exec a s count savedDepth next refusal badCol i) (by
      simp [loopEnv,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have prepReads : Inputs middle (("j@8094",u64 i)::loopEnv a s count savedDepth next refusal badCol i) :=
    inputs_of_agrees agree (by simp [loopEnv,commonEnv,LexState.values,CoreRules.Symbolic.read,Option.toExcept])
  have readsLoop : Inputs middle (loopEnv a s count savedDepth next refusal badCol i) := by
    intro nv member; exact prepReads nv (List.mem_cons_of_mem _ member)
  have rest : middle.todo = .loopTest copyPrep copyTest copyAnn copyBody previous :: c.todo := by
    cases prepared.segment with | normal _ rest _ => exact rest
  have firstTwo := first.trans (core_path prepared effect)
  have tested := loop_condition a middle s count savedDepth next refusal badCol i readsLoop upper slots
  by_cases inside : i < count
  · have trueTest : evalBool middle.frame middle.state copyTest = .ok true := by simpa [inside] using tested
    have nextStep := CoreRules.step_loopTest_true (prep := copyPrep) (body := copyBody) (ann := copyAnn)
      (previous := previous) lexerS3 { middle with todo := c.todo }
      (9007199254740991-i) trueTest (by rfl) (by rfl) (by rfl)
      (by rw [rank_shape]; rfl) (loop_measure a middle s count savedDepth next refusal badCol i readsLoop bound)
      (by omega) decrease
    have actual : step lexerS3 middle = .next { middle with todo := (Task.stmt copyBody ::
        Task.loopNext copyPrep copyTest copyAnn copyBody [9007199254740991-i] :: c.todo) } := by
      simpa only [←rest] using nextStep
    exact ⟨_,firstTwo.trans (Split.Path.todoStep (writes := rootWrites a) (mutable := []) a mInv.ready.live actual),
      mInv.todo _,prepReads,by simp [inside]⟩
  · have falseTest : evalBool middle.frame middle.state copyTest = .ok false := by simpa [inside] using tested
    have nextStep := CoreRules.step_loopTest_false lexerS3 { middle with todo := c.todo }
      (prep := copyPrep) (body := copyBody) (ann := copyAnn) (previous := previous) falseTest
    have actual : step lexerS3 middle = .next { middle with todo := c.todo } := by simpa only [←rest] using nextStep
    exact ⟨_,firstTwo.trans (Split.Path.todoStep (writes := rootWrites a) (mutable := []) a mInv.ready.live actual),
      mInv.todo _,prepReads,by simp [inside]⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
