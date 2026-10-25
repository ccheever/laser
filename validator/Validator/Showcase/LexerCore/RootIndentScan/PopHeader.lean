import Validator.Showcase.LexerCore.RootIndentScan.PopPrep
import Validator.Showcase.LexerCore.Rules.LoopSteps

/-!
[inferred] Admit a real frozen pop-loop header and execute its initialized
condition preparation. The endpoint retains the original pending loop test.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — annotation checks precede each pop test.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

 theorem pop_header_prepare (a : EntryInput) (c : Config) (rest : List Task)
    (count popped indent saved paid : Nat) (flag : Bool) (previous : Option (List Nat))
    (live : LiveFrame LaserFragment.fn_935 c) (buffers : RootBuffers a c)
    (stack : IndentStack a c a.scratch count paid)
    (inputs : Inputs c (popTestEnv count popped indent saved flag))
    (within : count ≤ saved) (savedBound : saved ≤ 5793) (indent64 : indent < 2^64)
    (todo : c.todo = .loopHead popPrep popCondition popAnnotation popBody previous :: rest) :
    ∃ t, Path a c t ∧
      t.todo = .loopTest popPrep popCondition popAnnotation popBody previous :: rest ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      ReadEffect popProtected c.frame c.state t.state ∧
      Inputs t (popPreparedEnv count popped indent saved (levelIndent c a.scratch (count-1)) flag) ∧
      evalBool t.frame t.state popCondition = .ok (decide (indent < levelIndent c a.scratch (count-1))) := by
  have annotationInputs : Inputs c (popAnnotationEnv count saved) := by
    intro nv member
    simp only [popAnnotationEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · exact inputs ("count@5214",u64 count) (by simp [popTestEnv])
    · exact inputs ("saved_count@6571",u64 saved) (by simp [popTestEnv])
  let base := {c with todo := rest}
  let d := {c with todo := .stmt popPrep :: .loopTest popPrep popCondition popAnnotation popBody previous :: rest}
  have stepHead : step lexerS3 c = .next d := by
    have rule := step_loopHead (prep := popPrep) (cond := popCondition) (body := popBody)
      (previous := previous) lexerS3 base
      (pop_invariants_checked base count saved annotationInputs stack.1 within savedBound)
    simpa only [base,Split.restore_todo todo] using rule
  have headerPath : Path a c d := Split.Path.todoStep a live stepHead
  have protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ popProtected := by
    simp [LaserFragment.fn_935,paramNames,popProtected,tabProtected]
  obtain ⟨t,path,afterTodo,frame,callers,effect,agree⟩ := read_path a d popPrep
    (.loopTest popPrep popCondition popAnnotation popBody previous :: rest)
    (Split.live_todo live _) rfl (agrees_of_inputs inputs) protectedNames (level_lengths_sound buffers)
    (top_fetch_sound a c count paid (levelIndent c a.scratch (count-1)) buffers stack rfl)
    (pop_prep_exec count popped indent saved (levelIndent c a.scratch (count-1)) flag stack.1 stack.2.1)
  have allInputs : Inputs t (popPreparedEnv count popped indent saved (levelIndent c a.scratch (count-1)) flag) := by
    apply inputs_of_agrees agree
    simp [popPreparedEnv,popTestEnv,Symbolic.read,Option.toExcept]
  have top64 : levelIndent c a.scratch (count-1) < 2^64 := BitVec.isLt _
  have condition : evalBool t.frame t.state popCondition = .ok (decide (indent < levelIndent c a.scratch (count-1))) := by
    unfold evalBool
    rw [eval_sound agree (Symbolic.noLengths_sound _ _) _ _
      (pop_condition_exec count popped indent saved (levelIndent c a.scratch (count-1)) flag indent64 top64)]
    rfl
  exact ⟨t,headerPath.trans path,afterTodo,frame,callers,effect,allInputs,condition⟩

#print axioms pop_header_prepare
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
