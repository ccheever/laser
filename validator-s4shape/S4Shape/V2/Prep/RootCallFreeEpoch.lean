import S4Shape.V2.Prep.RootCallFreeCoverage

-- @ref LLP 0002.003#118-s4-the-route — recover exact allocation-counter preservation from isolated call-free S3 executions.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768

theorem root_callfree_ordinary (valid : FlowTasks (fun _ => false) c.todo)
    (callers : c.callers = []) (next : step p c = .next t) : ¬ FrameTransfer c := by
  have actual := perform_of_next next
  cases todo : c.todo with
  | nil => exact False.elim (flowTasks_nonempty valid todo)
  | cons task rest =>
    cases task with
    | stmt stmt =>
      cases stmt
      case call dst name args site =>
        rw [todo] at valid
        have impossible := (flowTasks_call_tail valid).2
        cases impossible
      case ret es =>
        simp only [perform,performStmt,todo,callers,returnValues,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
        repeat' first | split at actual | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
        all_goals cases actual
      all_goals simp [FrameTransfer,todo]
    | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopNext prep condition ann body rank | loopBreak ann =>
      all_goals simp [FrameTransfer,todo]

theorem root_callfree_steps_no_allocation (path : Steps p n c t)
    (valid : FlowTasks (fun _ => false) c.todo) (callers : c.callers = []) :
    t.state.nextCell = c.state.nextCell := by
  induction path with
  | refl => rfl
  | @cons c m t n next tail ih =>
    have ordinary := root_callfree_ordinary valid callers next
    have same := Statements.preserves_frame ordinary next
    obtain ⟨active,todo,valid'⟩ := flowTasks_perform (suffix := []) valid (by simp) ordinary next
    have validM : FlowTasks (fun _ => false) m.todo := by rw [todo,List.append_nil]; exact valid'
    exact (ih validM (same.2.1.trans callers)).trans same.2.2

theorem root_callfree_checked_no_allocation {c t : Config}
    (callers : c.callers = [])
    (certificate : FlowTasks (fun _ => false) ([.stmt stmt] ++ rootLocalSentinel))
    (checked : CoreRules.Checked lexerS3 a stmt {c with todo := []} .normal [] t) :
    t.state.nextCell = c.state.nextCell := by
  have path := steps_outerSuffix (suffix := rootLocalSentinel) checked.segment.path
  apply root_callfree_steps_no_allocation path
  · simpa only [outerSuffix,callers,List.isEmpty_nil,ite_true,List.cons_append,List.nil_append] using certificate
  · simpa only [outerSuffix,callers,outerCallers] using callers

theorem root_callfree_epoch_lift {c : Config} {footprint : Addr → Prop} {P : Config → Prop}
    (callers : c.callers = [])
    (certificate : FlowTasks (fun _ => false) ([.stmt stmt] ++ rootLocalSentinel))
    (stable : ∀ t todo, P t → P {t with todo := todo})
    (run : ∃ t, CoreRules.Checked lexerS3 a stmt {c with todo := []} .normal [] t ∧
      Effect LaserFragment.fn_935 {c with todo := []} t footprint ∧ P t) :
    ∃ t, CoreRules.Checked lexerS3 a stmt c .normal [] t ∧ Effect LaserFragment.fn_935 c t footprint ∧ P t ∧
      t.state.nextCell = c.state.nextCell := by
  obtain ⟨last,checked,effect,post⟩ := run
  have lastCallers : last.callers = [] := by
    have scope : last.callers = c.callers := by cases checked.segment <;> assumption
    exact scope.trans callers
  have initialEq : outerSuffix c.todo {c with todo := []} = c := by
    cases c
    simp_all [outerSuffix,outerCallers]
  have actualChecked := root_checked_outerSuffix (suffix := c.todo) checked
  rw [initialEq] at actualChecked
  have actualEffect := root_effect_outerSuffix (suffix := c.todo) effect
  rw [initialEq] at actualEffect
  have epoch := root_callfree_checked_no_allocation callers certificate checked
  refine ⟨outerSuffix c.todo last,actualChecked,actualEffect,?_,epoch⟩
  simpa only [outerSuffix,lastCallers,outerCallers,List.isEmpty_nil,ite_true] using stable last (last.todo ++ c.todo) post

#print axioms root_callfree_checked_no_allocation
end S4Shape.Callee
