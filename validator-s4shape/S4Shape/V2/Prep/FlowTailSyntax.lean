import S4Shape.V2.Prep.TailSyntax
import S4Shape.V2.Prep.FlowSyntax

-- @ref LLP 0002.003#118-s4-the-route — preserve distinguished-call tail certificates across the frozen root's nearest-loop exits.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

def FlowTailTasks (target future : Stmt → Bool) (tasks : List Task) : Prop :=
  FlowTasks (fun _ => true) tasks ∧ tasksTails target future tasks = true

 theorem loopExit_tails (mode : Bool) (tails : tasksTails target future tasks = true) (depth : 0 < loopDepth tasks) :
    ∃ after_, loopExit mode tasks = .ok after_ ∧ tasksTails target future after_ = true := by
  induction tasks with
  | nil => simp [loopDepth] at depth
  | cons task rest ih =>
    have parts : taskTails target future task rest = true ∧ tasksTails target future rest = true := by
      simpa only [tasksTails,Bool.and_eq_true] using tails
    cases task with
    | loopNext prep cond ann body rank =>
      cases mode <;> refine ⟨_ :: rest,rfl,?_⟩
      all_goals simp_all [tasksTails,taskTails,Bool.and_eq_true]
    | stmt stmt | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopBreak ann =>
      all_goals exact ih parts.2 depth

 theorem tails_exit_perform (mode : Bool)
    (valid : FlowTasks allowed (.stmt (if mode then .continueLoop else .breakLoop) :: rest))
    (tails : tasksTails target future (.stmt (if mode then .continueLoop else .breakLoop) :: rest) = true)
    (todo : c.todo = (.stmt (if mode then .continueLoop else .breakLoop) :: rest) ++ suffix)
    (actual : perform p c = .ok (.next t)) :
    ∃ after_, t.todo = after_ ++ suffix ∧ tasksTails target future after_ = true := by
  have depth : 0 < loopDepth rest := by
    have check : 0 < loopDepth rest ∧ tasksScoped rest = true := by
      cases mode <;> simpa [tasksScoped,prepTaskScoped,prepStmtScoped] using valid.2.2.1
    exact check.1
  have tailCheck : tasksTails target future rest = true := by
    cases mode <;> simpa [tasksTails,taskTails,stmtTails] using tails
  obtain ⟨after_,exited,checked⟩ := loopExit_tails mode tailCheck depth
  have extended := loopExit_append exited suffix
  cases mode <;> simp only [Bool.false_eq_true,ite_false,ite_true,perform,performStmt,todo,List.cons_append,extended,
    Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
  all_goals cases actual; exact ⟨after_,rfl,checked⟩

theorem tasksTails_perform
    (valid : FlowTasks allowed active) (tails : tasksTails target future active = true) (todo : c.todo = active ++ suffix)
    (ordinary : ¬ FrameTransfer c) (next : step p c = .next t) :
    ∃ after_, t.todo = after_ ++ suffix ∧ tasksTails target future after_ = true := by
  have actual := perform_of_next next
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid rfl)
  | cons task rest =>
    cases task with
    | stmt stmt =>
      cases stmt
      case breakLoop => exact tails_exit_perform false valid tails todo actual
      case continueLoop => exact tails_exit_perform true valid tails todo actual
      all_goals simp only [FrameTransfer,todo,List.cons_append] at ordinary
      all_goals try {exact False.elim (ordinary trivial)}
      all_goals simp only [perform,performStmt,todo,List.cons_append,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' first
        | split at actual
        | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.not_false,
            Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at actual
      all_goals try contradiction
      all_goals cases actual
      all_goals first
        | solve | refine ⟨rest,rfl,?_⟩ <;> simp_all [tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,taskHeads,stmtHeads,List.all_cons,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]
        | solve | refine ⟨_ :: rest,rfl,?_⟩ <;> simp_all [tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,taskHeads,stmtHeads,List.all_cons,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]
        | solve | refine ⟨_ :: _ :: rest,rfl,?_⟩ <;> simp_all [tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,taskHeads,stmtHeads,List.all_cons,Bool.and_eq_true]
    | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopNext prep condition ann body rank | loopBreak ann =>
      all_goals simp only [perform,todo,List.cons_append,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' first
        | split at actual
        | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.not_true,Bool.not_false,
            Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at actual
      all_goals try contradiction
      all_goals cases actual
      all_goals first
        | solve | refine ⟨rest,rfl,?_⟩ <;> simp_all [tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,taskHeads,stmtHeads,List.all_cons,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]
        | solve | refine ⟨_ :: rest,rfl,?_⟩ <;> simp_all [tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,taskHeads,stmtHeads,List.all_cons,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]
        | solve | refine ⟨_ :: _ :: rest,rfl,?_⟩ <;> simp_all [tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,taskHeads,stmtHeads,List.all_cons,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]


 theorem flowTailTasks_perform
    (valid : FlowTailTasks target future active) (todo : c.todo = active ++ suffix)
    (ordinary : ¬ FrameTransfer c) (next : step p c = .next t) :
    ∃ after_, t.todo = after_ ++ suffix ∧ FlowTailTasks target future after_ := by
  obtain ⟨after_,afterTodo,flow⟩ := flowTasks_perform valid.1 todo ordinary next
  obtain ⟨after',afterTodo',tails⟩ := tasksTails_perform valid.1 valid.2 todo ordinary next
  have same : after' = after_ := List.append_cancel_right (afterTodo'.symm.trans afterTodo)
  subst after'
  exact ⟨after_,afterTodo,flow,tails⟩

 theorem flowTailSyntax_steps
    (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeInvariant frame suffix (FlowTailTasks target future) c) (path : Steps p n c d) :
    ScopeInvariant frame suffix (FlowTailTasks target future) d := by
  apply ScopeInvariant.steps old bound discipline (fun _ valid => flowTasks_nonempty valid.1) ?_
    (fun _ _ _ h todo transfer next => flowTailTasks_perform h todo transfer next) path
  intro dst name args site tail valid
  refine ⟨(flowTasks_call_tail valid.1).1,?_⟩
  have parts : taskTails target future (.stmt (.call dst name args site)) tail = true ∧ tasksTails target future tail = true := by
    simpa only [tasksTails,Bool.and_eq_true] using valid.2
  exact parts.2

end S4Shape.Callee
