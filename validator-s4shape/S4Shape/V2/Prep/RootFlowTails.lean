import S4Shape.V2.Prep.FlowTailSyntax

-- @ref LLP 0002.003#118-s4-the-route — preserve call-only tail certificates through nearest-loop exits after a distinguished root call.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

def rootStmtCallTails (target : Stmt → Bool) (future : CallSignature → Bool) : Stmt → List Task → Bool
  | .seq a b,tail => rootStmtCallTails target future a (.stmt b :: tail) && rootStmtCallTails target future b tail
  | .ite prep cond yes no,tail => rootStmtCallTails target future prep (.branch cond yes no :: tail) &&
      rootStmtCallTails target future yes tail && rootStmtCallTails target future no tail
  | .while prep _ _ body,tail => (stmtNoTarget target prep && stmtNoTarget target body) ||
      (flowCalls future prep && flowCalls future body && tail.all (flowTaskCalls future))
  | .breakLoop,_ | .continueLoop,_ => true
  | s,tail => if target s then tail.all (flowTaskCalls future) else true

def rootTaskCallTails (target : Stmt → Bool) (future : CallSignature → Bool) : Task → List Task → Bool
  | .stmt stmt,tail => rootStmtCallTails target future stmt tail
  | .branch _ yes no,tail => rootStmtCallTails target future yes tail && rootStmtCallTails target future no tail
  | .loopHead prep _ _ body _,tail | .loopTest prep _ _ body _,tail | .loopNext prep _ _ body _,tail =>
    (stmtNoTarget target prep && stmtNoTarget target body) ||
      (flowCalls future prep && flowCalls future body && tail.all (flowTaskCalls future))
  | .loopBreak _,_ => true

def rootTasksCallTails (target : Stmt → Bool) (future : CallSignature → Bool) : List Task → Bool
  | [] => true
  | task :: tail => rootTaskCallTails target future task tail && rootTasksCallTails target future tail

theorem rootStmtCallTails_of_noTarget (none : stmtNoTarget target stmt = true) :
    rootStmtCallTails target future stmt tail = true := by
  induction stmt generalizing tail with
  | seq a b ia ib => simp_all [stmtNoTarget,rootStmtCallTails,Bool.and_eq_true]
  | ite prep cond yes no ip iy ino => simp_all [stmtNoTarget,rootStmtCallTails,Bool.and_eq_true]
  | «while» prep cond ann body ip ib => simp_all [stmtNoTarget,rootStmtCallTails,Bool.and_eq_true]
  | breakLoop | continueLoop => rfl
  | _ => simp_all [stmtNoTarget,rootStmtCallTails,Bool.not_eq_true]

theorem rootStmtCallTails_of_future (heads : flowCalls future stmt = true)
    (tailHeads : tail.all (flowTaskCalls future) = true) : rootStmtCallTails target future stmt tail = true := by
  induction stmt generalizing tail with
  | seq a b ia ib => simp_all [flowCalls,rootStmtCallTails,flowTaskCalls,List.all_cons,Bool.and_eq_true]
  | ite prep cond yes no ip iy ino => simp_all [flowCalls,rootStmtCallTails,flowTaskCalls,List.all_cons,Bool.and_eq_true]
  | «while» prep cond ann body ip ib => simp_all [flowCalls,rootStmtCallTails,Bool.and_eq_true]
  | breakLoop | continueLoop => rfl
  | _ => simp_all [rootStmtCallTails]


def RootFlowCallTails (target : Stmt → Bool) (future : CallSignature → Bool) (tasks : List Task) : Prop :=
  FlowTasks (fun _ => true) tasks ∧ rootTasksCallTails target future tasks = true

 theorem root_loopExit_callTails (mode : Bool) (tails : rootTasksCallTails target future tasks = true) (depth : 0 < loopDepth tasks) :
    ∃ after_, loopExit mode tasks = .ok after_ ∧ rootTasksCallTails target future after_ = true := by
  induction tasks with
  | nil => simp [loopDepth] at depth
  | cons task rest ih =>
    have parts : rootTaskCallTails target future task rest = true ∧ rootTasksCallTails target future rest = true := by
      simpa only [rootTasksCallTails,Bool.and_eq_true] using tails
    cases task with
    | loopNext prep cond ann body rank =>
      cases mode <;> refine ⟨_ :: rest,rfl,?_⟩
      all_goals simp_all [rootTasksCallTails,rootTaskCallTails,Bool.and_eq_true]
    | stmt stmt | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopBreak ann =>
      all_goals exact ih parts.2 depth

 theorem root_callTails_exit_perform (mode : Bool)
    (valid : FlowTasks allowed (.stmt (if mode then .continueLoop else .breakLoop) :: rest))
    (tails : rootTasksCallTails target future (.stmt (if mode then .continueLoop else .breakLoop) :: rest) = true)
    (todo : c.todo = (.stmt (if mode then .continueLoop else .breakLoop) :: rest) ++ suffix)
    (actual : perform p c = .ok (.next t)) :
    ∃ after_, t.todo = after_ ++ suffix ∧ rootTasksCallTails target future after_ = true := by
  have depth : 0 < loopDepth rest := by
    have check : 0 < loopDepth rest ∧ tasksScoped rest = true := by
      cases mode <;> simpa [tasksScoped,prepTaskScoped,prepStmtScoped] using valid.2.2.1
    exact check.1
  have tailCheck : rootTasksCallTails target future rest = true := by
    cases mode <;> simpa [rootTasksCallTails,rootTaskCallTails,rootStmtCallTails] using tails
  obtain ⟨after_,exited,checked⟩ := root_loopExit_callTails mode tailCheck depth
  have extended := loopExit_append exited suffix
  cases mode <;> simp only [Bool.false_eq_true,ite_false,ite_true,perform,performStmt,todo,List.cons_append,extended,
    Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
  all_goals cases actual; exact ⟨after_,rfl,checked⟩

theorem root_callTails_perform
    (valid : FlowTasks allowed active) (tails : rootTasksCallTails target future active = true) (todo : c.todo = active ++ suffix)
    (ordinary : ¬ FrameTransfer c) (next : step p c = .next t) :
    ∃ after_, t.todo = after_ ++ suffix ∧ rootTasksCallTails target future after_ = true := by
  have actual := perform_of_next next
  cases active with
  | nil => exact False.elim (flowTasks_nonempty valid rfl)
  | cons task rest =>
    cases task with
    | stmt stmt =>
      cases stmt
      case breakLoop => exact root_callTails_exit_perform false valid tails todo actual
      case continueLoop => exact root_callTails_exit_perform true valid tails todo actual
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
        | solve | refine ⟨rest,rfl,?_⟩ <;> simp_all [rootTasksCallTails,rootTaskCallTails,rootStmtCallTails,rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls,flowCalls,List.all_cons,Bool.and_eq_true] <;> grind [rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls]
        | solve | refine ⟨_ :: rest,rfl,?_⟩ <;> simp_all [rootTasksCallTails,rootTaskCallTails,rootStmtCallTails,rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls,flowCalls,List.all_cons,Bool.and_eq_true] <;> grind [rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls]
        | solve | refine ⟨_ :: _ :: rest,rfl,?_⟩ <;> simp_all [rootTasksCallTails,rootTaskCallTails,rootStmtCallTails,rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls,flowCalls,List.all_cons,Bool.and_eq_true]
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
        | solve | refine ⟨rest,rfl,?_⟩ <;> simp_all [rootTasksCallTails,rootTaskCallTails,rootStmtCallTails,rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls,flowCalls,List.all_cons,Bool.and_eq_true] <;> grind [rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls]
        | solve | refine ⟨_ :: rest,rfl,?_⟩ <;> simp_all [rootTasksCallTails,rootTaskCallTails,rootStmtCallTails,rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls,flowCalls,List.all_cons,Bool.and_eq_true] <;> grind [rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls]
        | solve | refine ⟨_ :: _ :: rest,rfl,?_⟩ <;> simp_all [rootTasksCallTails,rootTaskCallTails,rootStmtCallTails,rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls,flowCalls,List.all_cons,Bool.and_eq_true] <;> grind [rootStmtCallTails_of_noTarget,rootStmtCallTails_of_future,flowTaskCalls]


 theorem root_flowCallTails_perform
    (valid : RootFlowCallTails target future active) (todo : c.todo = active ++ suffix)
    (ordinary : ¬ FrameTransfer c) (next : step p c = .next t) :
    ∃ after_, t.todo = after_ ++ suffix ∧ RootFlowCallTails target future after_ := by
  obtain ⟨after_,afterTodo,flow⟩ := flowTasks_perform valid.1 todo ordinary next
  obtain ⟨after',afterTodo',tails⟩ := root_callTails_perform valid.1 valid.2 todo ordinary next
  have same : after' = after_ := List.append_cancel_right (afterTodo'.symm.trans afterTodo)
  subst after'
  exact ⟨after_,afterTodo,flow,tails⟩

 theorem root_flowCallTails_steps
    (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeInvariant frame suffix (RootFlowCallTails target future) c) (path : Steps p n c d) :
    ScopeInvariant frame suffix (RootFlowCallTails target future) d := by
  apply ScopeInvariant.steps old bound discipline (fun _ valid => flowTasks_nonempty valid.1) ?_
    (fun _ _ _ h todo transfer next => root_flowCallTails_perform h todo transfer next) path
  intro dst name args site tail valid
  refine ⟨(flowTasks_call_tail valid.1).1,?_⟩
  have parts : rootTaskCallTails target future (.stmt (.call dst name args site)) tail = true ∧ rootTasksCallTails target future tail = true := by
    simpa only [rootTasksCallTails,Bool.and_eq_true] using valid.2
  exact parts.2


end S4Shape.Callee
