import S4Shape.V2.Prep.RootCallFreeEpoch

-- @ref LLP 0002.003#118-s4-the-route — retain exact allocation equality in the frozen refusal-recovery execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit RootSplit.Recovery
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false
variable {a : EntryInput} {origin c t : Config}

theorem root_recovery_pure_no_allocation (live : LiveFrame LaserFragment.fn_935 c) (reads : Inputs c env)
    (todo : c.todo = .stmt stmt :: rest)
    (executed : CoreRules.Symbolic.exec LaserFragment.fn_935.locals protectedNames
      CoreRules.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Path a c t ∧ t.todo = rest ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      CoreRules.LocalEffect c.frame protectedNames c.state t.state ∧
      CoreRules.Symbolic.Agrees t.frame t.state env' ∧ t.state.nextCell = c.state.nextCell := by
  obtain ⟨t,checked,frame,effect,agree⟩ := CoreRules.Symbolic.exec_sound lexerS3 a stmt
    { c with todo := rest } live.shape live.distinct (agrees_of_inputs reads)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) executed
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have path := core_path checked ((effect_of_local live frame callers effect).weaken
    (fun _ impossible => impossible.elim))
  have eq := Split.restore_todo todo
  exact ⟨t,by simpa only [eq] using path,
    by cases checked.segment <;> assumption,frame,callers,effect,agree,effect.1⟩

theorem root_recovery_loop_no_allocation (a : EntryInput) (c : Config) (s : LexState)
    (count savedDepth next refusal badCol : Nat) (ready : Ready a c s count savedDepth next refusal badCol)
    (reads : Inputs c (loopEnv a s count savedDepth next refusal badCol 0)) :
    ∃ t, Hoare.Checked lexerS3 a copyLoop c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧
      (Ready a t s count savedDepth next refusal badCol ∧ IndentStack a t a.scratch count s.base) ∧
      t.state.nextCell = c.state.nextCell := by
  apply root_callfree_epoch_lift ready.callers ?_ ?_ ?_
  · unfold FlowTasks
    repeat' constructor
    all_goals decide +kernel
  · intro t todo post
    exact ⟨post.1.todo todo,post.2⟩
  · obtain ⟨t,checked,after,stack,effect⟩ := copy_loop_checked a {c with todo := []} s count savedDepth next refusal badCol
      (ready.todo []) reads
    exact ⟨t,checked,effect,after,stack⟩

#print axioms root_recovery_loop_no_allocation
end S4Shape.Callee
