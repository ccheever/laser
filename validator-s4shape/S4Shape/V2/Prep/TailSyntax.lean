import S4Shape.V2.Prep.HeadSyntax

-- @ref LLP 0002.003#118-s4-the-route — certify the atomic statements remaining after a distinguished call, without executing the caller tail.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

def stmtNoTarget (target : Stmt → Bool) : Stmt → Bool
  | .seq a b => stmtNoTarget target a && stmtNoTarget target b
  | .ite prep _ yes no => stmtNoTarget target prep && stmtNoTarget target yes && stmtNoTarget target no
  | .while prep _ _ body => stmtNoTarget target prep && stmtNoTarget target body
  | s => !(target s)

def stmtTails (target future : Stmt → Bool) : Stmt → List Task → Bool
  | .seq a b,tail => stmtTails target future a (.stmt b :: tail) && stmtTails target future b tail
  | .ite prep cond yes no,tail => stmtTails target future prep (.branch cond yes no :: tail) &&
      stmtTails target future yes tail && stmtTails target future no tail
  | .while prep _ _ body,tail => (stmtNoTarget target prep && stmtNoTarget target body) ||
      (stmtHeads future prep && stmtHeads future body && tail.all (taskHeads future))
  | .breakLoop,_ | .continueLoop,_ => true
  | s,tail => if target s then tail.all (taskHeads future) else true

def taskTails (target future : Stmt → Bool) : Task → List Task → Bool
  | .stmt stmt,tail => stmtTails target future stmt tail
  | .branch _ yes no,tail => stmtTails target future yes tail && stmtTails target future no tail
  | .loopHead prep _ _ body _,tail | .loopTest prep _ _ body _,tail | .loopNext prep _ _ body _,tail =>
    (stmtNoTarget target prep && stmtNoTarget target body) ||
      (stmtHeads future prep && stmtHeads future body && tail.all (taskHeads future))
  | .loopBreak _,_ => true

def tasksTails (target future : Stmt → Bool) : List Task → Bool
  | [] => true
  | task :: tail => taskTails target future task tail && tasksTails target future tail

def TailTasks (target future : Stmt → Bool) (tasks : List Task) : Prop :=
  HeadTasks (fun _ => true) tasks ∧ tasksTails target future tasks = true

theorem tailTasks_nonempty (valid : TailTasks target future tasks) : tasks ≠ [] := headTasks_nonempty valid.1

theorem stmtTails_of_noTarget (none : stmtNoTarget target stmt = true) :
    stmtTails target future stmt tail = true := by
  induction stmt generalizing tail with
  | seq a b ia ib => simp_all [stmtNoTarget,stmtTails,Bool.and_eq_true]
  | ite prep cond yes no ip iy ino => simp_all [stmtNoTarget,stmtTails,Bool.and_eq_true]
  | «while» prep cond ann body ip ib => simp_all [stmtNoTarget,stmtTails,Bool.and_eq_true]
  | breakLoop | continueLoop => rfl
  | _ => simp_all [stmtNoTarget,stmtTails,Bool.not_eq_true]

theorem stmtTails_of_future (heads : stmtHeads future stmt = true)
    (tailHeads : tail.all (taskHeads future) = true) : stmtTails target future stmt tail = true := by
  induction stmt generalizing tail with
  | seq a b ia ib => simp_all [stmtHeads,stmtTails,taskHeads,List.all_cons,Bool.and_eq_true]
  | ite prep cond yes no ip iy ino => simp_all [stmtHeads,stmtTails,taskHeads,List.all_cons,Bool.and_eq_true]
  | «while» prep cond ann body ip ib => simp_all [stmtHeads,stmtTails,Bool.and_eq_true]
  | breakLoop | continueLoop => rfl
  | _ => simp_all [stmtTails]


theorem tailTasks_call_tail (valid : TailTasks target future (.stmt (.call dst name args site) :: tail)) :
    TailTasks target future tail :=
  by
  refine ⟨headTasks_call_tail valid.1,?_⟩
  have both : taskTails target future (.stmt (.call dst name args site)) tail = true ∧ tasksTails target future tail = true := by
    simpa only [tasksTails,Bool.and_eq_true] using valid.2
  exact both.2

theorem tailTasks_perform
    (discipline : TailTasks target future active) (todo : c.todo = active ++ suffix)
    (ordinary : ¬ FrameTransfer c) (next : step p c = .next t) :
    ∃ after_, t.todo = after_ ++ suffix ∧ TailTasks target future after_ := by
  have actual := perform_of_next next
  cases active with
  | nil => exact False.elim (tailTasks_nonempty discipline rfl)
  | cons task rest =>
    have good : taskHeads (fun _ => true) task = true ∧ rest.all (taskHeads (fun _ => true)) = true := by
      simpa only [TailTasks,List.all_cons,Bool.and_eq_true] using discipline.1.2
    have returns : prepTaskReturns task = true ∨ rest.any prepTaskReturns = true := by
      simpa only [List.any_cons,Bool.or_eq_true_iff] using discipline.1.1
    have tails := discipline.2
    cases task with
    | stmt stmt =>
      cases stmt <;> simp only [taskHeads,stmtHeads,Bool.and_eq_true] at good
      all_goals try {exact False.elim (Bool.noConfusion good.1)}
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
        | solve | refine ⟨rest,rfl,?_⟩ <;> simp_all [TailTasks,HeadTasks,tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]
        | solve | refine ⟨_ :: rest,rfl,?_⟩ <;> simp_all [TailTasks,HeadTasks,tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]
        | solve | refine ⟨_ :: _ :: rest,rfl,?_⟩ <;> simp_all [TailTasks,HeadTasks,tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true]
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
        | solve | refine ⟨rest,rfl,?_⟩ <;> simp_all [TailTasks,HeadTasks,tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]
        | solve | refine ⟨_ :: rest,rfl,?_⟩ <;> simp_all [TailTasks,HeadTasks,tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]
        | solve | refine ⟨_ :: _ :: rest,rfl,?_⟩ <;> simp_all [TailTasks,HeadTasks,tasksTails,taskTails,stmtTails,stmtTails_of_noTarget,stmtTails_of_future,List.any_cons,List.all_cons,prepTaskReturns,stmtReturns,taskHeads,stmtHeads,Bool.or_eq_true_iff,Bool.and_eq_true] <;> grind [stmtTails_of_noTarget,stmtTails_of_future,taskHeads]


theorem tailSyntax_steps
    (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (discipline : ScopeInvariant frame suffix (TailTasks target future) c) (path : Steps p n c d) :
    ScopeInvariant frame suffix (TailTasks target future) d :=
  ScopeInvariant.steps old bound discipline (fun _ => tailTasks_nonempty)
    (fun _ _ _ _ _ => tailTasks_call_tail)
    (fun _ _ _ h todo transfer next => tailTasks_perform h todo transfer next) path

end S4Shape.Callee
