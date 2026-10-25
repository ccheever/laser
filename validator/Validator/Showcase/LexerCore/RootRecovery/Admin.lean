import Validator.Showcase.LexerCore.RootRecovery.Loop

/-!
[inferred] Administrative paths retain the actual frozen task continuation;
scalar paths expose their ordinary local effect for resource transport.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — source task order and precise continuations.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

variable {a : EntryInput} {c t : Config}

theorem unroll_seq (live : LiveFrame LaserFragment.fn_935 c)
    (todo : c.todo = .stmt (.seq first second) :: rest) :
    Path a c { c with todo := .stmt first :: .stmt second :: rest } := by
  have step := step_seq lexerS3 { c with todo := rest } first second
  have eq := Split.restore_todo todo
  have actual : FragmentV1.step lexerS3 c = .next { c with todo := .stmt first :: .stmt second :: rest } := by
    simpa only [eq] using step
  exact Split.Path.todoStep a live actual

theorem unroll_ite {prep : Stmt} {cond : Expr} (live : LiveFrame LaserFragment.fn_935 c)
    (todo : c.todo = .stmt (.ite prep cond yes no) :: rest) :
    Path a c { c with todo := .stmt prep :: .branch cond yes no :: rest } := by
  apply Split.Path.todoStep a live
  simp [FragmentV1.step,perform,performStmt,todo,Pure.pure,Except.pure]

theorem select_branch {cond : Expr} (live : LiveFrame LaserFragment.fn_935 c)
    (todo : c.todo = .branch cond yes no :: rest)
    (eval : evalBool c.frame c.state cond = .ok flag) :
    Path a c { c with todo := .stmt (if flag then yes else no) :: rest } := by
  apply Split.Path.todoStep a live
  simp [FragmentV1.step,perform,todo,eval,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem pure_run (live : LiveFrame LaserFragment.fn_935 c) (reads : Inputs c env)
    (todo : c.todo = .stmt stmt :: rest)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames
      CoreRules.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      CoreRules.LocalEffect c.frame protectedNames c.state t.state ∧
      CoreRules.Symbolic.Agrees t.frame t.state env' := by
  obtain ⟨t,checked,frame,effect,agree⟩ := CoreRules.Symbolic.exec_sound lexerS3 a stmt
    { c with todo := rest } live.shape live.distinct (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have path := core_path checked ((effect_of_local live frame callers effect).weaken
    (fun _ impossible => impossible.elim))
  have eq := Split.restore_todo todo
  exact ⟨t,by simpa only [eq] using path,
    by cases checked.segment <;> assumption,frame,callers,effect,agree⟩

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
